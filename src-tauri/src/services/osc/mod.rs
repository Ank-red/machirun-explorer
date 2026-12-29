//! ローカルループバック限定の `VRChat` OSC Read-Only 受信アダプタ（`toolkit-machirun` 接続層）。

use crate::error::ExplorerError;
use crate::models::{
    OscBindMode, OscConfig, OscPoseEvent, OscRelayRole, OscRuntimeInfo, OscStatus, Pose,
};
use chrono::{DateTime, TimeZone, Utc};
use toolkit_machirun::{OscPosePacket, OscRelayError, OscRelayHandle, SharedPoseState};

/// OSC 座標受信時にフロントエンドへ送出するイベント名
pub const EVENT_OSC_POSE: &str = "explorer://osc-pose";

/// OSC リレーロール・稼働ステータス変化時にフロントエンドへ送出するイベント名
pub const EVENT_OSC_STATUS: &str = "explorer://osc-status";

/// 本アプリが購読・解除時に通知するアプリ識別子
pub const DEFAULT_APP_ID: &str = "machirun-explorer";

/// 単調非減少ミリ秒タイムスタンプを UTC `DateTime` へ変換する
pub(crate) fn ms_to_utc(ms: i64) -> DateTime<Utc> {
    Utc.timestamp_millis_opt(ms)
        .single()
        .unwrap_or_else(Utc::now)
}

/// `OscRelayError` をアプリケーション共通エラー型へ変換する
pub(crate) fn map_relay_error(err: OscRelayError) -> ExplorerError {
    match err {
        OscRelayError::InvalidConfig(msg) => ExplorerError::InvalidConfig(msg),
        OscRelayError::PortConflict(msg) => ExplorerError::OscConflict(msg),
        OscRelayError::Io(msg) => ExplorerError::Osc(msg),
    }
}

/// 受信設定を検証する（`toolkit-machirun` へ委譲）
pub fn validate_osc_config(config: OscConfig) -> Result<OscConfig, ExplorerError> {
    toolkit_machirun::validate_osc_config(config).map_err(map_relay_error)
}

/// `OscPosePacket` をフロントエンド通知用 `OscPoseEvent` へ変換する
pub fn to_pose_event(packet: OscPosePacket) -> OscPoseEvent {
    OscPoseEvent {
        pose: packet.pose,
        received_at: ms_to_utc(packet.received_at_ms),
    }
}

/// `VRChat` からの OSC Read-Only 座標受信および設定・リレー状態を管理するサービス
pub struct OscService {
    config: OscConfig,
    effective_mode: OscBindMode,
    bound_port: Option<u16>,
    relay_role: OscRelayRole,
    running: Option<OscRelayHandle>,
}

impl OscService {
    /// 共有 OSC 設定を読み込んだ停止状態のサービスを生成する
    pub fn new() -> Self {
        let initial = toolkit_machirun::load_shared_osc_config(None);
        Self::with_config(initial)
    }

    /// 指定した初期設定で停止状態のサービスを生成する
    pub fn with_config(config: OscConfig) -> Self {
        let effective_mode = config.mode;
        Self {
            config,
            effective_mode,
            bound_port: None,
            relay_role: OscRelayRole::Stopped,
            running: None,
        }
    }

    /// 受信タスクが現在稼働中かどうかを返す
    pub fn is_listening(&self) -> bool {
        self.running.as_ref().is_some_and(|r| !r.is_finished())
    }

    /// 現在保持している OSC 接続設定を返す
    pub fn config(&self) -> OscConfig {
        self.config.clone()
    }

    /// 共有 OSC 設定ファイルを再読込し、停止中であれば内部設定にも反映して返す
    pub fn reload_shared_config(&mut self) -> OscConfig {
        let loaded = toolkit_machirun::load_shared_osc_config(None);
        if !self.is_listening() {
            self.effective_mode = loaded.mode;
            self.config = loaded.clone();
        }
        loaded
    }

    /// 検証済み OSC 設定を共有ファイルへ保存し、停止中であれば内部設定にも反映する
    pub fn save_shared_config(&mut self, config: &OscConfig) -> Result<OscConfig, ExplorerError> {
        let saved =
            toolkit_machirun::save_shared_osc_config(config, None).map_err(map_relay_error)?;
        if !self.is_listening() {
            self.effective_mode = saved.mode;
            self.config = saved.clone();
        }
        Ok(saved)
    }

    /// 稼働中の受信ハンドルを取り出して停止状態へ遷移させる
    pub fn take_running(&mut self) -> Option<OscRelayHandle> {
        self.relay_role = OscRelayRole::Stopped;
        self.bound_port = None;
        self.effective_mode = self.config.mode;
        self.running.take()
    }

    /// 新規に起動した受信ハンドル・初期ロール・実効ポート情報を登録する
    pub fn set_running(
        &mut self,
        config: OscConfig,
        handle: OscRelayHandle,
        role: OscRelayRole,
        runtime: OscRuntimeInfo,
    ) {
        self.config = config;
        self.effective_mode = runtime.effective_mode;
        self.bound_port = Some(runtime.bound_port);
        self.relay_role = role;
        self.running = Some(handle);
    }

    /// リレー動作ロールを更新する（Follower から Leader への自動昇格時など）
    pub fn set_relay_role(&mut self, role: OscRelayRole) {
        self.relay_role = role;
    }

    /// 外部アプリとのポート競合状態を記録する
    pub fn set_conflict(&mut self, config: OscConfig) {
        self.effective_mode = config.mode;
        self.config = config;
        self.bound_port = None;
        self.relay_role = OscRelayRole::Conflict;
        self.running = None;
    }

    /// 現在の OSC 受信ステータススナップショットを構築する
    pub fn status(
        &self,
        latest_pose: Option<Pose>,
        last_received_at: Option<DateTime<Utc>>,
    ) -> OscStatus {
        let is_listening = self.is_listening();
        let relay_role = if is_listening {
            self.relay_role
        } else if self.relay_role == OscRelayRole::Conflict {
            OscRelayRole::Conflict
        } else {
            OscRelayRole::Stopped
        };
        OscStatus {
            is_listening,
            mode: if is_listening {
                self.effective_mode
            } else {
                self.config.mode
            },
            host: self.config.host.clone(),
            recv_port: self.config.recv_port,
            bound_port: if is_listening { self.bound_port } else { None },
            relay_role,
            latest_pose,
            last_received_at,
        }
    }
}

impl Default for OscService {
    fn default() -> Self {
        Self::new()
    }
}

/// `OSCQuery` 自動割当または Leader / Follower 共存リレー付き OSC 受信タスクを起動する
pub async fn spawn_osc_listener<F, R>(
    config: &OscConfig,
    app_id: &str,
    shared: SharedPoseState,
    on_pose: F,
    on_role: R,
) -> Result<(OscRelayHandle, OscRelayRole, OscRuntimeInfo), OscRelayError>
where
    F: Fn(OscPoseEvent) + Send + 'static,
    R: Fn(OscRelayRole) + Send + 'static,
{
    let spawned = toolkit_machirun::spawn_osc_listener(
        config,
        app_id,
        shared,
        move |packet| on_pose(to_pose_event(packet)),
        on_role,
    )
    .await?;
    Ok((spawned.handle, spawned.initial_role, spawned.runtime))
}

#[cfg(test)]
mod tests;
