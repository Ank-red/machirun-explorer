//! ローカルループバック限定の VRChat OSC Read-Only 受信および自律共有リレーサービス。

#[cfg(test)]
use super::osc_protocol::OSC_ADDR_CAMERA_POSE;
pub use super::osc_protocol::validate_osc_config;
use super::osc_relay::{RoleMode, run_relay_loop, try_subscribe_follower};
use crate::error::ExplorerError;
use crate::models::{OscConfig, OscPoseEvent, OscRelayRole, OscStatus, Pose};
use chrono::{DateTime, Utc};
use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use tokio::net::UdpSocket;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// OSC 座標受信時にフロントエンドへ送出するイベント名
pub const EVENT_OSC_POSE: &str = "explorer://osc-pose";

/// 本アプリが購読・解除時に通知するアプリ識別子
const RELAY_APP_ID: &str = "machirun-explorer";

/// 稼働中の OSC 受信タスクハンドル
pub struct OscRunning {
    stop_tx: oneshot::Sender<()>,
    join_handle: JoinHandle<()>,
    role: Arc<Mutex<OscRelayRole>>,
    #[cfg(test)]
    bound_port: u16,
}

impl OscRunning {
    pub fn is_finished(&self) -> bool {
        self.join_handle.is_finished()
    }

    #[cfg(test)]
    pub fn relay_role(&self) -> OscRelayRole {
        self.role
            .lock()
            .map(|g| *g)
            .unwrap_or(OscRelayRole::Stopped)
    }

    pub fn role_arc(&self) -> Arc<Mutex<OscRelayRole>> {
        Arc::clone(&self.role)
    }

    pub async fn stop(self) {
        let _ = self.stop_tx.send(());
        let _ = self.join_handle.await;
    }

    pub fn signal_stop(self) {
        let _ = self.stop_tx.send(());
        self.join_handle.abort();
    }
}

/// VRChat からの OSC Read-Only 座標受信およびリレー状態を管理するサービス
pub struct OscService {
    config: OscConfig,
    conflict: bool,
    running: Option<OscRunning>,
}

impl OscService {
    pub fn new() -> Self {
        Self {
            config: OscConfig::default(),
            conflict: false,
            running: None,
        }
    }

    pub fn is_listening(&self) -> bool {
        self.running.as_ref().is_some_and(|r| !r.is_finished())
    }

    pub fn config(&self) -> OscConfig {
        self.config.clone()
    }

    pub fn take_running(&mut self) -> Option<OscRunning> {
        self.conflict = false;
        self.running.take()
    }

    pub fn set_running(&mut self, config: OscConfig, running: OscRunning) {
        self.config = config;
        self.conflict = false;
        self.running = Some(running);
    }

    pub fn set_conflict(&mut self, config: OscConfig) {
        self.config = config;
        self.conflict = true;
        self.running = None;
    }

    pub fn status(
        &self,
        latest_pose: Option<Pose>,
        last_received_at: Option<DateTime<Utc>>,
    ) -> OscStatus {
        let is_listening = self.is_listening();
        let relay_role = if is_listening {
            self.running
                .as_ref()
                .and_then(|r| r.role_arc().lock().ok().map(|g| *g))
                .unwrap_or(OscRelayRole::Stopped)
        } else if self.conflict {
            OscRelayRole::Conflict
        } else {
            OscRelayRole::Stopped
        };
        OscStatus {
            is_listening,
            host: self.config.host.clone(),
            recv_port: self.config.recv_port,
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

/// ループバック限定 OSC 受信タスクを起動する
pub async fn spawn_osc_listener<F>(
    config: &OscConfig,
    latest_pose: Arc<Mutex<Option<Pose>>>,
    last_received_at: Arc<Mutex<Option<DateTime<Utc>>>>,
    on_pose: F,
) -> Result<OscRunning, ExplorerError>
where
    F: Fn(OscPoseEvent) + Send + 'static,
{
    spawn_osc_listener_with_app_id(config, RELAY_APP_ID, latest_pose, last_received_at, on_pose)
        .await
}

pub(crate) async fn spawn_osc_listener_with_app_id<F>(
    config: &OscConfig,
    app_id: &str,
    latest_pose: Arc<Mutex<Option<Pose>>>,
    last_received_at: Arc<Mutex<Option<DateTime<Utc>>>>,
    on_pose: F,
) -> Result<OscRunning, ExplorerError>
where
    F: Fn(OscPoseEvent) + Send + 'static,
{
    let validated = validate_osc_config(config.clone())?;
    let ip = validated.host.parse::<IpAddr>().map_err(|_| {
        ExplorerError::InvalidConfig(format!("無効な OSC ホストです: {}", validated.host))
    })?;
    let bind_addr = SocketAddr::new(ip, validated.recv_port);
    let (mode, initial_role) = match UdpSocket::bind(bind_addr).await {
        Ok(recv_sock) => (RoleMode::Leader { recv_sock }, OscRelayRole::Leader),
        Err(err) if err.kind() == ErrorKind::AddrInUse => {
            let (sub_sock, session_nonce) = try_subscribe_follower(ip, bind_addr, app_id).await?;
            (
                RoleMode::Follower {
                    sub_sock,
                    session_nonce,
                },
                OscRelayRole::Follower,
            )
        }
        Err(err) => {
            return Err(ExplorerError::Osc(format!(
                "UDP ポート {bind_addr} のバインドに失敗しました: {err}"
            )));
        }
    };

    let role = Arc::new(Mutex::new(initial_role));
    let (stop_tx, stop_rx) = oneshot::channel();
    let app_id_owned = app_id.to_string();
    let role_for_task = Arc::clone(&role);
    let join_handle = tokio::spawn(run_relay_loop(
        mode,
        bind_addr,
        app_id_owned,
        role_for_task,
        stop_rx,
        latest_pose,
        last_received_at,
        on_pose,
    ));

    Ok(OscRunning {
        stop_tx,
        join_handle,
        role,
        #[cfg(test)]
        bound_port: validated.recv_port,
    })
}

#[cfg(test)]
#[path = "osc_tests.rs"]
mod tests;
