//! ローカルループバック限定の VRChat OSC Read-Only 受信および自律共有リレーサービス。
//!
//! 同一ポートを複数の Machirun 系アプリで安全に共有するため、以下の制御アドレスによる
//! ループバック限定 Leader/Follower リレープロトコルを実装する。
//! - `/machirun/osc/sub` `[Int(nonce), String(app_id)]`
//! - `/machirun/osc/ack` `[Int(nonce), Int(leader_port)]`
//! - `/machirun/osc/unsub` `[String(app_id)]`
//! - `/machirun/osc/yield` `[Int(leader_port)]`

use crate::error::ExplorerError;
use crate::models::{OscConfig, OscPoseEvent, OscRelayRole, OscStatus, Pose};
use chrono::{DateTime, Utc};
use rosc::{OscMessage, OscPacket, OscType};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::net::UdpSocket;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// VRChat ユーザーカメラの座標・姿勢エンドポイント（Read-Only 受信専用）
pub const OSC_ADDR_CAMERA_POSE: &str = "/usercamera/Pose";

/// OSC 座標受信時にフロントエンドへ送出するイベント名
pub const EVENT_OSC_POSE: &str = "explorer://osc-pose";

/// 共有リレー購読要求アドレス（`[Int(nonce), String(app_id)]`）
pub const OSC_ADDR_RELAY_SUB: &str = "/machirun/osc/sub";

/// 共有リレー購読応答アドレス（`[Int(nonce), Int(leader_port)]`）
pub const OSC_ADDR_RELAY_ACK: &str = "/machirun/osc/ack";

/// 共有リレー購読解除アドレス（`[String(app_id)]`）
pub const OSC_ADDR_RELAY_UNSUB: &str = "/machirun/osc/unsub";

/// 共有リレー親機停止通知アドレス（`[Int(leader_port)]`）
pub const OSC_ADDR_RELAY_YIELD: &str = "/machirun/osc/yield";

/// 共有リレー制御メッセージの共通プレフィックス
const OSC_RELAY_PREFIX: &str = "/machirun/osc/";

/// 本アプリが購読・解除時に通知するアプリ識別子
const RELAY_APP_ID: &str = "machirun-explorer";

/// 同時に転送できる購読者の上限数
const MAX_RELAY_SUBSCRIBERS: usize = 16;

/// 購読者エントリの有効期限（TTL）
const RELAY_SUBSCRIBER_TTL: Duration = Duration::from_secs(6);

/// フォロワーがハートビートを再送する間隔
const RELAY_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(2);

/// フォロワーが親機無応答とみなして昇格／再購読を試みる時間
const RELAY_FOLLOWER_TIMEOUT: Duration = Duration::from_secs(5);

/// 購読要求の 1 回目待機時間（0ms 送信後）
const RELAY_SUB_FIRST_WAIT: Duration = Duration::from_millis(100);

/// 購読要求の 2 回目待機時間（100ms 送信後、合計 250ms）
const RELAY_SUB_SECOND_WAIT: Duration = Duration::from_millis(150);

/// 親機が期限切れ購読者を定期掃除する間隔
const RELAY_SWEEP_INTERVAL: Duration = Duration::from_secs(2);

/// フロントエンド UI 向けのリアルタイム座標通知の最小間隔（最大 10Hz）
const UI_EMIT_INTERVAL: Duration = Duration::from_millis(100);

/// 購読要求 nonce 生成用の単調増加カウンタ
static NONCE_COUNTER: AtomicU32 = AtomicU32::new(1);

/// 親機が保持するループバック購読者エントリ
struct RelaySubscriber {
    expires_at: Instant,
}

/// 受信タスク内で稼働中のリレー役割ソケット状態
enum RoleMode {
    Leader {
        recv_sock: UdpSocket,
        send_sock: UdpSocket,
    },
    Follower {
        sub_sock: UdpSocket,
        current_nonce: i32,
    },
}

/// 稼働中の OSC 受信タスクハンドル（停止時に yield/unsub を送り UDP ソケットを解放する）
pub struct OscRunning {
    stop_tx: oneshot::Sender<()>,
    join_handle: JoinHandle<()>,
    role: Arc<Mutex<OscRelayRole>>,
    #[cfg(test)]
    bound_port: u16,
}

impl OscRunning {
    /// 受信タスクが終了済みかどうかを返す
    pub fn is_finished(&self) -> bool {
        self.join_handle.is_finished()
    }

    /// 現在の共有リレー役割を返す
    #[cfg(test)]
    pub fn relay_role(&self) -> OscRelayRole {
        self.role
            .lock()
            .map(|g| *g)
            .unwrap_or(OscRelayRole::Stopped)
    }

    /// 共有リレー役割の参照 Arc を複製する
    pub fn role_arc(&self) -> Arc<Mutex<OscRelayRole>> {
        Arc::clone(&self.role)
    }

    /// 実効受信ポート番号（`0` 指定時は OS 割当ポート）を返す
    #[cfg(test)]
    pub fn bound_port(&self) -> u16 {
        self.bound_port
    }

    /// 受信ループへ停止を通知し、`yield` / `unsub` 送信およびソケット解放完了まで待機する
    pub async fn stop(self) {
        let _ = self.stop_tx.send(());
        let _ = self.join_handle.await;
    }

    /// 非同期待機なしで即座に停止シグナルを送信しタスクを中断する（アプリ終了時用）
    pub fn signal_stop(self) {
        let _ = self.stop_tx.send(());
        self.join_handle.abort();
    }
}

/// VRChat からの OSC 座標 Read-Only 受信および設定状態を管理するサービス
pub struct OscService {
    config: OscConfig,
    running: Option<OscRunning>,
    relay_role: Arc<Mutex<OscRelayRole>>,
}

impl OscService {
    /// 既定設定（`127.0.0.1` / 受信 `9001`）でサービスを生成する
    pub fn new() -> Self {
        Self {
            config: OscConfig::default(),
            running: None,
            relay_role: Arc::new(Mutex::new(OscRelayRole::Stopped)),
        }
    }

    /// 現在の OSC 設定を返す
    pub fn config(&self) -> OscConfig {
        self.config.clone()
    }

    /// OSC 受信ループが稼働中かどうかを返す
    pub fn is_listening(&self) -> bool {
        self.running.as_ref().is_some_and(|r| !r.is_finished())
    }

    /// 稼働中ハンドルを取り出す（ロック外で非同期停止させるため）
    pub fn take_running(&mut self) -> Option<OscRunning> {
        if let Ok(mut guard) = self.relay_role.lock() {
            *guard = OscRelayRole::Stopped;
        }
        self.running.take()
    }

    /// 稼働中ハンドルと適用済み設定を登録する
    pub fn set_running(&mut self, config: OscConfig, running: OscRunning) {
        self.relay_role = running.role_arc();
        self.config = config;
        self.running = Some(running);
    }

    /// 外部アプリ占有によるポート競合状態を記録する
    pub fn set_conflict(&mut self, config: OscConfig) {
        self.config = config;
        self.running = None;
        self.relay_role = Arc::new(Mutex::new(OscRelayRole::Conflict));
    }

    /// 現在の稼働ステータススナップショットを構築する
    pub fn status(
        &self,
        latest_pose: Option<Pose>,
        last_received_at: Option<DateTime<Utc>>,
    ) -> OscStatus {
        let is_listening = self.is_listening();
        let raw_role = self
            .relay_role
            .lock()
            .map(|g| *g)
            .unwrap_or(OscRelayRole::Stopped);
        let relay_role = if is_listening {
            raw_role
        } else if raw_role == OscRelayRole::Conflict {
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

/// OSC 接続設定を検証・正規化する（ループバックアドレスのみ許可）
pub fn validate_osc_config(config: OscConfig) -> Result<OscConfig, ExplorerError> {
    let raw_host = config.host.trim();
    if raw_host.is_empty() {
        return Err(ExplorerError::InvalidConfig(
            "OSC ホストが空です".to_string(),
        ));
    }
    let normalized_host = if raw_host == "127.0.0.1" || raw_host.eq_ignore_ascii_case("localhost") {
        "127.0.0.1".to_string()
    } else if raw_host == "::1" || raw_host == "[::1]" {
        "::1".to_string()
    } else {
        return Err(ExplorerError::InvalidConfig(format!(
            "OSC ホストはループバックアドレス（127.0.0.1 / localhost / ::1）のみ指定できます: {raw_host}"
        )));
    };
    if config.recv_port == 0 {
        return Err(ExplorerError::InvalidConfig(
            "OSC 受信ポート番号には 1〜65535 を指定してください".to_string(),
        ));
    }
    Ok(OscConfig {
        host: normalized_host,
        recv_port: config.recv_port,
    })
}

/// UDP ソケットをループバックへバインドし、Leader または Follower として受信タスクを起動する
pub async fn spawn_osc_listener<F>(
    config: &OscConfig,
    latest_pose: Arc<Mutex<Option<Pose>>>,
    last_received_at: Arc<Mutex<Option<DateTime<Utc>>>>,
    on_pose: F,
) -> Result<OscRunning, ExplorerError>
where
    F: Fn(OscPoseEvent) + Send + 'static,
{
    let validated = validate_osc_config(config.clone())?;
    spawn_osc_listener_internal(
        &validated.host,
        validated.recv_port,
        RELAY_APP_ID.to_string(),
        latest_pose,
        last_received_at,
        on_pose,
    )
    .await
}

/// 任意のポート・識別子で受信タスクを起動する内部関数（`0` ポートは単体テスト用）
async fn spawn_osc_listener_internal<F>(
    host: &str,
    recv_port: u16,
    app_id: String,
    latest_pose: Arc<Mutex<Option<Pose>>>,
    last_received_at: Arc<Mutex<Option<DateTime<Utc>>>>,
    on_pose: F,
) -> Result<OscRunning, ExplorerError>
where
    F: Fn(OscPoseEvent) + Send + 'static,
{
    let bind_addr_str = format_socket_addr(host, recv_port);
    let ephemeral_addr_str = format_socket_addr(host, 0);

    let (initial_mode, effective_port, leader_addr, initial_role) = match UdpSocket::bind(
        &bind_addr_str,
    )
    .await
    {
        Ok(recv_sock) => {
            let actual_port = recv_sock
                .local_addr()
                .map_err(|err| {
                    ExplorerError::Osc(format!("受信ポート情報の取得に失敗しました: {err}"))
                })?
                .port();
            let leader_addr: SocketAddr =
                format_socket_addr(host, actual_port)
                    .parse()
                    .map_err(|err| {
                        ExplorerError::Osc(format!("リレーアドレスの解析に失敗しました: {err}"))
                    })?;
            let send_sock = UdpSocket::bind(&ephemeral_addr_str).await.map_err(|err| {
                ExplorerError::Osc(format!("転送用 UDP ソケットの確保に失敗しました: {err}"))
            })?;
            (
                RoleMode::Leader {
                    recv_sock,
                    send_sock,
                },
                actual_port,
                leader_addr,
                OscRelayRole::Leader,
            )
        }
        Err(err) if err.kind() == ErrorKind::AddrInUse => {
            let leader_addr: SocketAddr = bind_addr_str.parse().map_err(|parse_err| {
                ExplorerError::Osc(format!("リレーアドレスの解析に失敗しました: {parse_err}"))
            })?;
            let sub_sock = UdpSocket::bind(&ephemeral_addr_str)
                .await
                .map_err(|sub_err| {
                    ExplorerError::Osc(format!("共有受信ソケットの確保に失敗しました: {sub_err}"))
                })?;
            let Some(nonce) =
                negotiate_subscription(&sub_sock, leader_addr, &app_id, recv_port).await
            else {
                return Err(ExplorerError::OscConflict(format!(
                    "UDP ポート {bind_addr_str} は他のアプリ（Machirun 以外）に使用されています。ポート番号を変更するか、使用中のアプリを終了してください。"
                )));
            };
            (
                RoleMode::Follower {
                    sub_sock,
                    current_nonce: nonce,
                },
                recv_port,
                leader_addr,
                OscRelayRole::Follower,
            )
        }
        Err(err) => {
            return Err(ExplorerError::Osc(format!(
                "UDP ポート {bind_addr_str} のバインドに失敗しました: {err}"
            )));
        }
    };

    let role = Arc::new(Mutex::new(initial_role));
    let role_for_task = Arc::clone(&role);
    let (stop_tx, stop_rx) = oneshot::channel();

    let join_handle = tokio::spawn(async move {
        run_relay_loop(
            initial_mode,
            leader_addr,
            ephemeral_addr_str,
            effective_port,
            app_id,
            stop_rx,
            role_for_task,
            latest_pose,
            last_received_at,
            on_pose,
        )
        .await;
    });

    Ok(OscRunning {
        stop_tx,
        join_handle,
        role,
        #[cfg(test)]
        bound_port: effective_port,
    })
}

/// Leader / Follower 双方のイベント処理と自動昇格・再購読を担うメインループ
#[allow(clippy::too_many_arguments)]
async fn run_relay_loop<F>(
    mut mode: RoleMode,
    leader_addr: SocketAddr,
    ephemeral_addr_str: String,
    leader_port: u16,
    app_id: String,
    mut stop_rx: oneshot::Receiver<()>,
    role: Arc<Mutex<OscRelayRole>>,
    latest_pose: Arc<Mutex<Option<Pose>>>,
    last_received_at: Arc<Mutex<Option<DateTime<Utc>>>>,
    mut on_pose: F,
) where
    F: Fn(OscPoseEvent) + Send + 'static,
{
    let mut last_emitted: Option<Instant> = None;

    loop {
        match mode {
            RoleMode::Leader {
                recv_sock,
                send_sock,
            } => {
                set_role(&role, OscRelayRole::Leader);
                run_leader_loop(
                    &recv_sock,
                    &send_sock,
                    leader_port,
                    &mut stop_rx,
                    &latest_pose,
                    &last_received_at,
                    &mut last_emitted,
                    on_pose,
                )
                .await;
                return;
            }
            RoleMode::Follower {
                sub_sock,
                current_nonce,
            } => {
                set_role(&role, OscRelayRole::Follower);
                match run_follower_loop(
                    &sub_sock,
                    leader_addr,
                    leader_port,
                    &app_id,
                    current_nonce,
                    &mut stop_rx,
                    &latest_pose,
                    &last_received_at,
                    &mut last_emitted,
                    on_pose,
                )
                .await
                {
                    FollowerExit::Stopped => {
                        set_role(&role, OscRelayRole::Stopped);
                        return;
                    }
                    FollowerExit::NeedsTransition(returned_on_pose) => {
                        on_pose = returned_on_pose;
                        match try_promote_or_resubscribe(
                            sub_sock,
                            leader_addr,
                            &ephemeral_addr_str,
                            leader_port,
                            &app_id,
                        )
                        .await
                        {
                            Some(next_mode) => mode = next_mode,
                            None => {
                                set_role(&role, OscRelayRole::Conflict);
                                return;
                            }
                        }
                    }
                }
            }
        }
    }
}

enum FollowerExit<F> {
    Stopped,
    NeedsTransition(F),
}

/// 親機（Leader）として受信・購読者管理・生 UDP ペイロード転送・停止時 yield を処理する
#[allow(clippy::too_many_arguments)]
async fn run_leader_loop<F>(
    recv_sock: &UdpSocket,
    send_sock: &UdpSocket,
    leader_port: u16,
    stop_rx: &mut oneshot::Receiver<()>,
    latest_pose: &Arc<Mutex<Option<Pose>>>,
    last_received_at: &Arc<Mutex<Option<DateTime<Utc>>>>,
    last_emitted: &mut Option<Instant>,
    on_pose: F,
) where
    F: Fn(OscPoseEvent) + Send + 'static,
{
    let mut buf = [0u8; 4096];
    let mut subscribers: HashMap<SocketAddr, RelaySubscriber> = HashMap::new();
    let mut sweep_interval = tokio::time::interval(RELAY_SWEEP_INTERVAL);
    sweep_interval.tick().await;

    loop {
        tokio::select! {
            _ = &mut *stop_rx => {
                broadcast_yield(send_sock, &mut subscribers, leader_port).await;
                break;
            }
            _ = sweep_interval.tick() => {
                prune_expired_subscribers(&mut subscribers, Instant::now());
            }
            recv = recv_sock.recv_from(&mut buf) => {
                let Ok((len, src)) = recv else { continue };
                let payload = &buf[..len];
                let decoded = rosc::decoder::decode_udp(payload).ok().map(|(_, p)| p);

                if let Some(packet) = decoded.as_ref()
                    && is_relay_control_packet(packet)
                {
                    if !src.ip().is_loopback() {
                        continue;
                    }
                    handle_leader_control_packet(
                        send_sock,
                        packet,
                        src,
                        leader_port,
                        &mut subscribers,
                    )
                    .await;
                    continue;
                }

                // `/machirun/osc/*` 以外の全 UDP ペイロードを購読者へ即転送
                let now = Instant::now();
                prune_expired_subscribers(&mut subscribers, now);
                for sub_addr in subscribers.keys() {
                    let _ = send_sock.send_to(payload, *sub_addr).await;
                }

                if let Some(packet) = decoded.as_ref() {
                    handle_pose_packet(
                        packet,
                        latest_pose,
                        last_received_at,
                        last_emitted,
                        &on_pose,
                    );
                }
            }
        }
    }
}

/// 子機（Follower）として共有受信・2 秒ハートビート・5 秒タイムアウト／yield 検出を処理する
#[allow(clippy::too_many_arguments)]
async fn run_follower_loop<F>(
    sub_sock: &UdpSocket,
    leader_addr: SocketAddr,
    leader_port: u16,
    app_id: &str,
    mut current_nonce: i32,
    stop_rx: &mut oneshot::Receiver<()>,
    latest_pose: &Arc<Mutex<Option<Pose>>>,
    last_received_at: &Arc<Mutex<Option<DateTime<Utc>>>>,
    last_emitted: &mut Option<Instant>,
    on_pose: F,
) -> FollowerExit<F>
where
    F: Fn(OscPoseEvent) + Send + 'static,
{
    let mut buf = [0u8; 4096];
    let mut heartbeat = tokio::time::interval(RELAY_HEARTBEAT_INTERVAL);
    heartbeat.tick().await;
    let mut last_leader_activity = Instant::now();

    loop {
        tokio::select! {
            _ = &mut *stop_rx => {
                if let Some(bytes) = encode_relay_unsub(app_id) {
                    let _ = sub_sock.send_to(&bytes, leader_addr).await;
                }
                return FollowerExit::Stopped;
            }
            _ = heartbeat.tick() => {
                if last_leader_activity.elapsed() >= RELAY_FOLLOWER_TIMEOUT {
                    return FollowerExit::NeedsTransition(on_pose);
                }
                current_nonce = next_nonce();
                if let Some(bytes) = encode_relay_sub(current_nonce, app_id) {
                    let _ = sub_sock.send_to(&bytes, leader_addr).await;
                }
            }
            recv = sub_sock.recv_from(&mut buf) => {
                let Ok((len, src)) = recv else { continue };
                if !src.ip().is_loopback() {
                    continue;
                }
                let decoded = rosc::decoder::decode_udp(&buf[..len]).ok().map(|(_, p)| p);
                if let Some(packet) = decoded.as_ref()
                    && is_relay_control_packet(packet)
                {
                    if let Some((ack_nonce, ack_port)) = parse_relay_ack(packet)
                        && ack_nonce == current_nonce
                        && ack_port == i32::from(leader_port)
                    {
                        last_leader_activity = Instant::now();
                    } else if let Some(yield_port) = parse_relay_yield(packet)
                        && yield_port == i32::from(leader_port)
                    {
                        return FollowerExit::NeedsTransition(on_pose);
                    }
                    continue;
                }

                last_leader_activity = Instant::now();
                if let Some(packet) = decoded.as_ref() {
                    handle_pose_packet(
                        packet,
                        latest_pose,
                        last_received_at,
                        last_emitted,
                        &on_pose,
                    );
                }
            }
        }
    }
}

/// Follower 離脱契機（`yield` 受信または 5 秒無応答）で Leader 昇格または再購読を試みる
async fn try_promote_or_resubscribe(
    sub_sock: UdpSocket,
    leader_addr: SocketAddr,
    ephemeral_addr_str: &str,
    leader_port: u16,
    app_id: &str,
) -> Option<RoleMode> {
    match UdpSocket::bind(leader_addr).await {
        Ok(recv_sock) => {
            let send_sock = UdpSocket::bind(ephemeral_addr_str).await.ok()?;
            Some(RoleMode::Leader {
                recv_sock,
                send_sock,
            })
        }
        Err(err) if err.kind() == ErrorKind::AddrInUse => {
            let nonce = negotiate_subscription(&sub_sock, leader_addr, app_id, leader_port).await?;
            Some(RoleMode::Follower {
                sub_sock,
                current_nonce: nonce,
            })
        }
        Err(_) => None,
    }
}

/// `sub` を最大 2 回（0ms / 100ms、合計 250ms 待機）送信して `ack` を検証する
async fn negotiate_subscription(
    sub_sock: &UdpSocket,
    leader_addr: SocketAddr,
    app_id: &str,
    expected_leader_port: u16,
) -> Option<i32> {
    let nonce = next_nonce();
    let sub_bytes = encode_relay_sub(nonce, app_id)?;
    let waits = [RELAY_SUB_FIRST_WAIT, RELAY_SUB_SECOND_WAIT];

    for wait in waits {
        if sub_sock.send_to(&sub_bytes, leader_addr).await.is_err() {
            return None;
        }
        if wait_for_matching_ack(sub_sock, nonce, expected_leader_port, wait).await {
            return Some(nonce);
        }
    }
    None
}

/// 指定制限時間内に nonce・ポート番号一致のループバック `ack` が届くか待機する
async fn wait_for_matching_ack(
    sub_sock: &UdpSocket,
    expected_nonce: i32,
    expected_leader_port: u16,
    timeout: Duration,
) -> bool {
    let deadline = Instant::now() + timeout;
    let mut buf = [0u8; 512];

    loop {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            return false;
        };
        if remaining.is_zero() {
            return false;
        }
        let Ok(Ok((len, src))) =
            tokio::time::timeout(remaining, sub_sock.recv_from(&mut buf)).await
        else {
            return false;
        };
        if !src.ip().is_loopback() {
            continue;
        }
        let Ok((_, packet)) = rosc::decoder::decode_udp(&buf[..len]) else {
            continue;
        };
        if let Some((ack_nonce, ack_port)) = parse_relay_ack(&packet)
            && ack_nonce == expected_nonce
            && ack_port == i32::from(expected_leader_port)
        {
            return true;
        }
    }
}

/// 親機側でループバック限定の制御パケット（`sub` / `unsub`）を処理する
async fn handle_leader_control_packet(
    send_sock: &UdpSocket,
    packet: &OscPacket,
    src: SocketAddr,
    leader_port: u16,
    subscribers: &mut HashMap<SocketAddr, RelaySubscriber>,
) {
    let now = Instant::now();
    if let Some(nonce) = parse_relay_sub(packet) {
        prune_expired_subscribers(subscribers, now);
        if !subscribers.contains_key(&src) && subscribers.len() >= MAX_RELAY_SUBSCRIBERS {
            return;
        }
        subscribers.insert(
            src,
            RelaySubscriber {
                expires_at: now + RELAY_SUBSCRIBER_TTL,
            },
        );
        if let Some(ack_bytes) = encode_relay_ack(nonce, leader_port) {
            let _ = send_sock.send_to(&ack_bytes, src).await;
        }
    } else if parse_relay_unsub(packet).is_some() {
        subscribers.remove(&src);
    }
}

/// 親機停止時にアクティブな全購読者へ `/machirun/osc/yield` を送出する
async fn broadcast_yield(
    send_sock: &UdpSocket,
    subscribers: &mut HashMap<SocketAddr, RelaySubscriber>,
    leader_port: u16,
) {
    prune_expired_subscribers(subscribers, Instant::now());
    let Some(yield_bytes) = encode_relay_yield(leader_port) else {
        return;
    };
    for sub_addr in subscribers.keys() {
        let _ = send_sock.send_to(&yield_bytes, *sub_addr).await;
    }
}

/// 期限切れの購読者エントリを削除する
fn prune_expired_subscribers(subscribers: &mut HashMap<SocketAddr, RelaySubscriber>, now: Instant) {
    subscribers.retain(|_, sub| sub.expires_at > now);
}

/// `/usercamera/Pose` を抽出して状態更新および UI イベント通知（最大 10Hz）を行う
fn handle_pose_packet<F>(
    packet: &OscPacket,
    latest_pose: &Arc<Mutex<Option<Pose>>>,
    last_received_at: &Arc<Mutex<Option<DateTime<Utc>>>>,
    last_emitted: &mut Option<Instant>,
    on_pose: &F,
) where
    F: Fn(OscPoseEvent) + Send + 'static,
{
    if let Some(pose) = extract_pose_from_packet(packet) {
        let received_at = Utc::now();
        if let Ok(mut guard) = latest_pose.lock() {
            *guard = Some(pose);
        }
        if let Ok(mut guard) = last_received_at.lock() {
            *guard = Some(received_at);
        }

        let should_emit = last_emitted.is_none_or(|prev| prev.elapsed() >= UI_EMIT_INTERVAL);
        if should_emit {
            *last_emitted = Some(Instant::now());
            on_pose(OscPoseEvent { pose, received_at });
        }
    }
}

fn set_role(role: &Arc<Mutex<OscRelayRole>>, next: OscRelayRole) {
    if let Ok(mut guard) = role.lock() {
        *guard = next;
    }
}

fn next_nonce() -> i32 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let seq = NONCE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let raw = (nanos ^ std::process::id().wrapping_mul(2_654_435_761) ^ seq) as i32;
    if raw == 0 { 1 } else { raw }
}

/// ホストとポートから IPv4 / IPv6 両対応のソケットアドレス文字列を組み立てる
fn format_socket_addr(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

fn is_relay_control_packet(packet: &OscPacket) -> bool {
    match packet {
        OscPacket::Message(msg) => msg.addr.starts_with(OSC_RELAY_PREFIX),
        OscPacket::Bundle(bundle) => bundle.content.iter().any(is_relay_control_packet),
    }
}

fn parse_relay_sub(packet: &OscPacket) -> Option<i32> {
    let OscPacket::Message(msg) = packet else {
        return None;
    };
    if msg.addr != OSC_ADDR_RELAY_SUB || msg.args.len() < 2 {
        return None;
    }
    match (&msg.args[0], &msg.args[1]) {
        (OscType::Int(nonce), OscType::String(_)) => Some(*nonce),
        _ => None,
    }
}

fn parse_relay_ack(packet: &OscPacket) -> Option<(i32, i32)> {
    let OscPacket::Message(msg) = packet else {
        return None;
    };
    if msg.addr != OSC_ADDR_RELAY_ACK || msg.args.len() < 2 {
        return None;
    }
    match (&msg.args[0], &msg.args[1]) {
        (OscType::Int(nonce), OscType::Int(leader_port)) => Some((*nonce, *leader_port)),
        _ => None,
    }
}

fn parse_relay_unsub(packet: &OscPacket) -> Option<&str> {
    let OscPacket::Message(msg) = packet else {
        return None;
    };
    if msg.addr != OSC_ADDR_RELAY_UNSUB || msg.args.is_empty() {
        return None;
    }
    match &msg.args[0] {
        OscType::String(app_id) => Some(app_id.as_str()),
        _ => None,
    }
}

fn parse_relay_yield(packet: &OscPacket) -> Option<i32> {
    let OscPacket::Message(msg) = packet else {
        return None;
    };
    if msg.addr != OSC_ADDR_RELAY_YIELD || msg.args.is_empty() {
        return None;
    }
    match &msg.args[0] {
        OscType::Int(leader_port) => Some(*leader_port),
        _ => None,
    }
}

fn encode_relay_sub(nonce: i32, app_id: &str) -> Option<Vec<u8>> {
    encode_osc_message(
        OSC_ADDR_RELAY_SUB,
        vec![OscType::Int(nonce), OscType::String(app_id.to_string())],
    )
}

fn encode_relay_ack(nonce: i32, leader_port: u16) -> Option<Vec<u8>> {
    encode_osc_message(
        OSC_ADDR_RELAY_ACK,
        vec![OscType::Int(nonce), OscType::Int(i32::from(leader_port))],
    )
}

fn encode_relay_unsub(app_id: &str) -> Option<Vec<u8>> {
    encode_osc_message(
        OSC_ADDR_RELAY_UNSUB,
        vec![OscType::String(app_id.to_string())],
    )
}

fn encode_relay_yield(leader_port: u16) -> Option<Vec<u8>> {
    encode_osc_message(
        OSC_ADDR_RELAY_YIELD,
        vec![OscType::Int(i32::from(leader_port))],
    )
}

fn encode_osc_message(addr: &str, args: Vec<OscType>) -> Option<Vec<u8>> {
    rosc::encoder::encode(&OscPacket::Message(OscMessage {
        addr: addr.to_string(),
        args,
    }))
    .ok()
}

/// OSC パケット（単一メッセージまたはバンドル）から `/usercamera/Pose` を抽出する
fn extract_pose_from_packet(packet: &OscPacket) -> Option<Pose> {
    match packet {
        OscPacket::Message(msg) if msg.addr == OSC_ADDR_CAMERA_POSE => parse_pose_args(&msg.args),
        OscPacket::Message(_) => None,
        OscPacket::Bundle(bundle) => bundle
            .content
            .iter()
            .rev()
            .find_map(extract_pose_from_packet),
    }
}

/// OSC 引数配列から空間座標・姿勢（`x, y, z, rx, ry, rz`）を取り出す
fn parse_pose_args(args: &[OscType]) -> Option<Pose> {
    if args.len() < 3 {
        return None;
    }
    let x = osc_arg_as_f32(&args[0])?;
    let y = osc_arg_as_f32(&args[1])?;
    let z = osc_arg_as_f32(&args[2])?;
    let rx = args.get(3).and_then(osc_arg_as_f32).unwrap_or(0.0);
    let ry = args.get(4).and_then(osc_arg_as_f32).unwrap_or(0.0);
    let rz = args.get(5).and_then(osc_arg_as_f32).unwrap_or(0.0);

    if ![x, y, z, rx, ry, rz].into_iter().all(f32::is_finite) {
        return None;
    }

    Some(Pose {
        x,
        y,
        z,
        rx,
        ry,
        rz,
    })
}

fn osc_arg_as_f32(arg: &OscType) -> Option<f32> {
    match arg {
        OscType::Float(v) => Some(*v),
        OscType::Double(v) => Some(*v as f32),
        _ => None,
    }
}

#[cfg(test)]
#[path = "osc_tests.rs"]
mod tests;
