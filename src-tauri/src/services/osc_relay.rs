//! ループバック OSC Leader/Follower 認証付きリレー実行ループ。

use super::osc_protocol::{
    DecodedOscDatagram, RelayControl, UI_EMIT_INTERVAL, decode_incoming_datagram,
    disable_udp_connreset, encode_relay_ack, encode_relay_sub, encode_relay_unsub,
    encode_relay_yield, ephemeral_loopback_addr, generate_session_nonce,
};
use crate::error::ExplorerError;
use crate::models::{OscPoseEvent, OscRelayRole, Pose};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::net::UdpSocket;
use tokio::sync::oneshot;

const MAX_RELAY_SUBSCRIBERS: usize = 16;
const RELAY_SUBSCRIBER_TTL: Duration = Duration::from_secs(6);
const RELAY_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(2);
const RELAY_FOLLOWER_TIMEOUT: Duration = Duration::from_secs(5);
const RELAY_SUB_FIRST_WAIT: Duration = Duration::from_millis(100);
const RELAY_SUB_SECOND_WAIT: Duration = Duration::from_millis(150);
const RELAY_SWEEP_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug, Clone)]
pub(crate) struct RelaySubscriber {
    app_id: String,
    nonce: i32,
    expires_at: Instant,
}

pub(crate) enum RoleMode {
    Leader {
        recv_sock: UdpSocket,
    },
    Follower {
        sub_sock: UdpSocket,
        session_nonce: i32,
    },
}

pub(crate) async fn try_subscribe_follower(
    ip: IpAddr,
    leader_addr: SocketAddr,
    app_id: &str,
) -> Result<(UdpSocket, i32), ExplorerError> {
    let sub_sock = UdpSocket::bind(ephemeral_loopback_addr(ip))
        .await
        .map_err(|err| ExplorerError::Osc(format!("共有受信用ソケット作成失敗: {err}")))?;
    disable_udp_connreset(&sub_sock);

    let session_nonce = generate_session_nonce();
    let sub_bytes = encode_relay_sub(session_nonce, app_id)?;
    let _ = sub_sock.send_to(&sub_bytes, leader_addr).await;

    let mut buf = [0u8; 2048];
    let expected_port = leader_addr.port();

    for (attempt, wait) in [RELAY_SUB_FIRST_WAIT, RELAY_SUB_SECOND_WAIT]
        .into_iter()
        .enumerate()
    {
        if attempt > 0 {
            let _ = sub_sock.send_to(&sub_bytes, leader_addr).await;
        }
        let deadline = Instant::now() + wait;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            match tokio::time::timeout(remaining, sub_sock.recv_from(&mut buf)).await {
                Ok(Ok((len, src))) if src == leader_addr => {
                    if let Some(DecodedOscDatagram::Control(RelayControl::Ack {
                        nonce,
                        leader_port,
                    })) = decode_incoming_datagram(&buf[..len])
                        && nonce == session_nonce
                        && leader_port == expected_port
                    {
                        return Ok((sub_sock, session_nonce));
                    }
                }
                Ok(Ok(_)) => {}
                Ok(Err(err)) if err.kind() == ErrorKind::ConnectionReset => {}
                Ok(Err(_)) => break,
                Err(_) => break,
            }
        }
    }

    Err(ExplorerError::OscConflict(format!(
        "UDP ポート {leader_addr} は他の非 Machirun アプリに占有されています（250ms 応答なし）"
    )))
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_relay_loop<F>(
    mut mode: RoleMode,
    bind_addr: SocketAddr,
    app_id: String,
    role_arc: Arc<Mutex<OscRelayRole>>,
    mut stop_rx: oneshot::Receiver<()>,
    latest_pose: Arc<Mutex<Option<Pose>>>,
    last_received_at: Arc<Mutex<Option<DateTime<Utc>>>>,
    on_pose: F,
) where
    F: Fn(OscPoseEvent),
{
    let mut buf = [0u8; 4096];
    let mut last_emitted: Option<Instant> = None;
    let ip = bind_addr.ip();
    let leader_port = bind_addr.port();

    loop {
        match mode {
            RoleMode::Leader { recv_sock } => {
                set_role(&role_arc, OscRelayRole::Leader);
                disable_udp_connreset(&recv_sock);
                let mut subscribers: HashMap<SocketAddr, RelaySubscriber> = HashMap::new();
                let mut sweep = tokio::time::interval(RELAY_SWEEP_INTERVAL);
                sweep.tick().await;

                loop {
                    tokio::select! {
                        _ = &mut stop_rx => {
                            let now = Instant::now();
                            subscribers.retain(|_, s| s.expires_at > now);
                            for (&addr, sub) in &subscribers {
                                if let Ok(bytes) = encode_relay_yield(leader_port, sub.nonce) {
                                    let _ = recv_sock.send_to(&bytes, addr).await;
                                }
                            }
                            set_role(&role_arc, OscRelayRole::Stopped);
                            return;
                        }
                        _ = sweep.tick() => {
                            let now = Instant::now();
                            subscribers.retain(|_, s| s.expires_at > now);
                        }
                        recv = recv_sock.recv_from(&mut buf) => {
                            let (len, src) = match recv {
                                Ok(pair) => pair,
                                Err(err) if err.kind() == ErrorKind::ConnectionReset => continue,
                                Err(_) => continue,
                            };
                            let payload = &buf[..len];
                            let Some(decoded) = decode_incoming_datagram(payload) else {
                                continue;
                            };
                            match decoded {
                                DecodedOscDatagram::Control(ctrl) => {
                                    if src.ip().is_loopback() {
                                        handle_leader_control(&recv_sock, leader_port, src, ctrl, &mut subscribers).await;
                                    }
                                }
                                DecodedOscDatagram::UserCamera {
                                    latest_pose: pose,
                                    sanitized_payload,
                                } => {
                                    if let Some(p) = pose {
                                        record_and_emit_pose(p, &latest_pose, &last_received_at, &mut last_emitted, &on_pose);
                                    }
                                    let now = Instant::now();
                                    subscribers.retain(|_, s| s.expires_at > now);
                                    let forward = sanitized_payload.as_deref().unwrap_or(payload);
                                    for &addr in subscribers.keys() {
                                        let _ = recv_sock.send_to(forward, addr).await;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            RoleMode::Follower {
                sub_sock,
                session_nonce,
            } => {
                set_role(&role_arc, OscRelayRole::Follower);
                disable_udp_connreset(&sub_sock);
                let mut last_contact = Instant::now();
                let mut heartbeat = tokio::time::interval(RELAY_HEARTBEAT_INTERVAL);
                heartbeat.tick().await;
                let mut watchdog = tokio::time::interval(Duration::from_millis(500));
                watchdog.tick().await;

                let need_promote = loop {
                    tokio::select! {
                        _ = &mut stop_rx => {
                            if let Ok(unsub) = encode_relay_unsub(session_nonce, &app_id) {
                                let _ = sub_sock.send_to(&unsub, bind_addr).await;
                            }
                            set_role(&role_arc, OscRelayRole::Stopped);
                            return;
                        }
                        _ = heartbeat.tick() => {
                            if let Ok(sub) = encode_relay_sub(session_nonce, &app_id) {
                                let _ = sub_sock.send_to(&sub, bind_addr).await;
                            }
                        }
                        _ = watchdog.tick() => {
                            if last_contact.elapsed() >= RELAY_FOLLOWER_TIMEOUT {
                                break true;
                            }
                        }
                        recv = sub_sock.recv_from(&mut buf) => {
                            let (len, src) = match recv {
                                Ok(pair) => pair,
                                Err(err) if err.kind() == ErrorKind::ConnectionReset => continue,
                                Err(_) => continue,
                            };
                            if src != bind_addr {
                                continue;
                            }
                            let Some(decoded) = decode_incoming_datagram(&buf[..len]) else {
                                continue;
                            };
                            match decoded {
                                DecodedOscDatagram::Control(RelayControl::Ack {
                                    nonce,
                                    leader_port: ack_port,
                                }) if nonce == session_nonce && ack_port == leader_port => {
                                    last_contact = Instant::now();
                                }
                                DecodedOscDatagram::Control(RelayControl::Yield {
                                    leader_port: yield_port,
                                    nonce,
                                }) if yield_port == leader_port && nonce.is_none_or(|n| n == session_nonce) => {
                                    break true;
                                }
                                DecodedOscDatagram::Control(_) => {}
                                DecodedOscDatagram::UserCamera {
                                    latest_pose: pose, ..
                                } => {
                                    last_contact = Instant::now();
                                    if let Some(p) = pose {
                                        record_and_emit_pose(p, &latest_pose, &last_received_at, &mut last_emitted, &on_pose);
                                    }
                                }
                            }
                        }
                    }
                };
                drop(sub_sock);
                if !need_promote {
                    set_role(&role_arc, OscRelayRole::Stopped);
                    return;
                }
                mode = match UdpSocket::bind(bind_addr).await {
                    Ok(recv_sock) => RoleMode::Leader { recv_sock },
                    Err(err) if err.kind() == ErrorKind::AddrInUse => {
                        match try_subscribe_follower(ip, bind_addr, &app_id).await {
                            Ok((new_sock, new_nonce)) => RoleMode::Follower {
                                sub_sock: new_sock,
                                session_nonce: new_nonce,
                            },
                            Err(_) => {
                                set_role(&role_arc, OscRelayRole::Conflict);
                                return;
                            }
                        }
                    }
                    Err(_) => {
                        set_role(&role_arc, OscRelayRole::Conflict);
                        return;
                    }
                };
            }
        }
    }
}

async fn handle_leader_control(
    leader_sock: &UdpSocket,
    leader_port: u16,
    src: SocketAddr,
    ctrl: RelayControl,
    subscribers: &mut HashMap<SocketAddr, RelaySubscriber>,
) {
    let now = Instant::now();
    subscribers.retain(|_, s| s.expires_at > now);

    match ctrl {
        RelayControl::Sub { nonce, app_id } => {
            let can_update = subscribers
                .get(&src)
                .is_some_and(|existing| existing.nonce == nonce || existing.app_id == app_id);
            if can_update || subscribers.len() < MAX_RELAY_SUBSCRIBERS {
                subscribers.insert(
                    src,
                    RelaySubscriber {
                        app_id,
                        nonce,
                        expires_at: now + RELAY_SUBSCRIBER_TTL,
                    },
                );
                if let Ok(ack) = encode_relay_ack(nonce, leader_port) {
                    let _ = leader_sock.send_to(&ack, src).await;
                }
            }
        }
        RelayControl::Unsub { nonce, app_id } => {
            subscribers.retain(|addr, sub| match nonce {
                Some(n) => !(*addr == src && sub.nonce == n && sub.app_id == app_id),
                None => !(*addr == src && sub.app_id == app_id),
            });
        }
        RelayControl::Ack { .. } | RelayControl::Yield { .. } | RelayControl::Other => {}
    }
}

fn record_and_emit_pose<F>(
    pose: Pose,
    latest_pose: &Arc<Mutex<Option<Pose>>>,
    last_received_at: &Arc<Mutex<Option<DateTime<Utc>>>>,
    last_emitted: &mut Option<Instant>,
    on_pose: &F,
) where
    F: Fn(OscPoseEvent),
{
    let received_at = Utc::now();
    if let Ok(mut guard) = latest_pose.lock() {
        *guard = Some(pose);
    }
    if let Ok(mut guard) = last_received_at.lock() {
        *guard = Some(received_at);
    }
    if last_emitted.is_none_or(|prev| prev.elapsed() >= UI_EMIT_INTERVAL) {
        *last_emitted = Some(Instant::now());
        on_pose(OscPoseEvent { pose, received_at });
    }
}

fn set_role(role_arc: &Arc<Mutex<OscRelayRole>>, role: OscRelayRole) {
    if let Ok(mut guard) = role_arc.lock() {
        *guard = role;
    }
}
