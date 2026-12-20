//! ローカルループバック限定の VRChat OSC Read-Only 受信サービス。

use crate::error::ExplorerError;
use crate::models::{OscConfig, OscPoseEvent, OscStatus, Pose};
use chrono::{DateTime, Utc};
use rosc::{OscPacket, OscType};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::net::UdpSocket;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// VRChat ユーザーカメラの座標・姿勢エンドポイント（Read-Only 受信専用）
pub const OSC_ADDR_CAMERA_POSE: &str = "/usercamera/Pose";

/// OSC 座標受信時にフロントエンドへ送出するイベント名
pub const EVENT_OSC_POSE: &str = "explorer://osc-pose";

/// フロントエンド UI 向けのリアルタイム座標通知の最小間隔（最大 10Hz）
const UI_EMIT_INTERVAL: Duration = Duration::from_millis(100);

/// 稼働中の OSC 受信タスクハンドル（停止時に UDP ソケットを確実に解放する）
pub struct OscRunning {
    stop_tx: oneshot::Sender<()>,
    join_handle: JoinHandle<()>,
}

impl OscRunning {
    /// 受信タスクが終了済みかどうかを返す
    pub fn is_finished(&self) -> bool {
        self.join_handle.is_finished()
    }

    /// 受信ループへ停止を通知し、UDP ソケットが解放されるまで待機する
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
}

impl OscService {
    /// 既定設定（`127.0.0.1` / 受信 `9001`）でサービスを生成する
    pub fn new() -> Self {
        Self {
            config: OscConfig::default(),
            running: None,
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
        self.running.take()
    }

    /// 稼働中ハンドルと適用済み設定を登録する
    pub fn set_running(&mut self, config: OscConfig, running: OscRunning) {
        self.config = config;
        self.running = Some(running);
    }

    /// 現在の稼働ステータススナップショットを構築する
    pub fn status(
        &self,
        latest_pose: Option<Pose>,
        last_received_at: Option<DateTime<Utc>>,
    ) -> OscStatus {
        OscStatus {
            is_listening: self.is_listening(),
            host: self.config.host.clone(),
            recv_port: self.config.recv_port,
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

/// ホストとポートから IPv4 / IPv6 両対応のソケットアドレス文字列を組み立てる
fn format_socket_addr(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// UDP ソケットをループバックへバインドして OSC 座標 Read-Only 受信タスクを起動する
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
    let bind_addr = format_socket_addr(&validated.host, validated.recv_port);
    let socket = UdpSocket::bind(&bind_addr).await.map_err(|err| {
        ExplorerError::Osc(format!(
            "UDP ポート {bind_addr} のバインドに失敗しました: {err}"
        ))
    })?;

    let (stop_tx, mut stop_rx) = oneshot::channel();
    let join_handle = tokio::spawn(async move {
        let mut buf = [0u8; 4096];
        let mut last_emitted: Option<Instant> = None;

        loop {
            tokio::select! {
                _ = &mut stop_rx => break,
                recv = socket.recv_from(&mut buf) => {
                    let Ok((len, _)) = recv else { continue };
                    let Ok((_, packet)) = rosc::decoder::decode_udp(&buf[..len]) else {
                        continue;
                    };

                    if let Some(pose) = extract_pose_from_packet(&packet) {
                        let received_at = Utc::now();
                        if let Ok(mut guard) = latest_pose.lock() {
                            *guard = Some(pose);
                        }
                        if let Ok(mut guard) = last_received_at.lock() {
                            *guard = Some(received_at);
                        }

                        let should_emit = last_emitted
                            .is_none_or(|prev| prev.elapsed() >= UI_EMIT_INTERVAL);
                        if should_emit {
                            last_emitted = Some(Instant::now());
                            on_pose(OscPoseEvent { pose, received_at });
                        }
                    }
                }
            }
        }
    });

    Ok(OscRunning {
        stop_tx,
        join_handle,
    })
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
mod tests {
    use super::*;

    #[test]
    fn allows_only_loopback_hosts_and_normalizes_localhost() {
        let v4 = validate_osc_config(OscConfig {
            host: " 127.0.0.1 ".to_string(),
            recv_port: 9001,
        })
        .expect("127.0.0.1 は許可されるべき");
        assert_eq!(v4.host, "127.0.0.1");

        let lh = validate_osc_config(OscConfig {
            host: "LOCALHOST".to_string(),
            recv_port: 9001,
        })
        .expect("localhost は 127.0.0.1 へ正規化されるべき");
        assert_eq!(lh.host, "127.0.0.1");

        let v6 = validate_osc_config(OscConfig {
            host: "::1".to_string(),
            recv_port: 9001,
        })
        .expect("::1 は許可されるべき");
        assert_eq!(v6.host, "::1");
        assert_eq!(format_socket_addr(&v6.host, v6.recv_port), "[::1]:9001");
    }

    #[test]
    fn rejects_non_loopback_or_wildcard_osc_hosts() {
        for bad in [
            "0.0.0.0",
            "::",
            "192.168.1.10",
            "8.8.8.8",
            "example.com",
            "",
        ] {
            let res = validate_osc_config(OscConfig {
                host: bad.to_string(),
                recv_port: 9001,
            });
            assert!(
                res.is_err(),
                "非ループバックホスト '{bad}' は拒否されるべき"
            );
        }
    }
}
