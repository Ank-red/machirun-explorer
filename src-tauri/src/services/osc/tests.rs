//! Explorer OSC 接続アダプタ（`toolkit-machirun` 委譲・Leader/Follower 昇格・競合分類）の単体テスト。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::net::UdpSocket;

#[test]
fn validates_loopback_hosts_and_rejects_wildcard_bind() {
    let lh = validate_osc_config(OscConfig {
        mode: OscBindMode::Auto,
        host: "LOCALHOST".to_string(),
        recv_port: 9001,
    })
    .expect("localhost ok");
    assert_eq!(lh.mode, OscBindMode::Auto);
    assert_eq!(lh.host, "127.0.0.1");
    assert_eq!(lh.recv_port, 9001);

    assert!(
        validate_osc_config(OscConfig {
            mode: OscBindMode::Manual,
            host: "0.0.0.0".to_string(),
            recv_port: 9001,
        })
        .is_err()
    );
    assert!(
        validate_osc_config(OscConfig {
            mode: OscBindMode::Manual,
            host: "127.0.0.1".to_string(),
            recv_port: 0,
        })
        .is_err()
    );
}

#[test]
fn converts_pose_packet_and_classifies_port_conflict_error() {
    let packet = OscPosePacket {
        pose: Pose {
            x: 1.5,
            y: 2.0,
            z: 3.5,
            rx: 0.0,
            ry: 90.0,
            rz: 0.0,
        },
        received_at_ms: 1_700_000_000_123,
    };
    let ev = to_pose_event(packet);
    assert_eq!(ev.pose.x, 1.5);
    assert_eq!(ev.received_at.timestamp_millis(), 1_700_000_000_123);

    let conflict_err = map_relay_error(OscRelayError::PortConflict("occupied".to_string()));
    assert!(matches!(conflict_err, ExplorerError::OscConflict(_)));

    let io_err = map_relay_error(OscRelayError::Io("io".to_string()));
    assert!(matches!(io_err, ExplorerError::Osc(_)));
}

#[tokio::test]
async fn spawns_leader_and_follower_and_promotes_on_yield() {
    let probe = UdpSocket::bind("127.0.0.1:0")
        .await
        .expect("bind ephemeral");
    let port = probe.local_addr().expect("local addr").port();
    drop(probe);

    let cfg = OscConfig {
        mode: OscBindMode::Manual,
        host: "127.0.0.1".to_string(),
        recv_port: port,
    };
    let _leader_addr = SocketAddr::from(([127, 0, 0, 1], port));

    let leader_shared = SharedPoseState::default();
    let follower_shared = SharedPoseState::default();
    let follower_role = Arc::new(Mutex::new(OscRelayRole::Stopped));
    let follower_role_cb = Arc::clone(&follower_role);

    let (leader_handle, leader_init, leader_runtime) =
        spawn_osc_listener(&cfg, DEFAULT_APP_ID, leader_shared.clone(), |_| {}, |_| {})
            .await
            .expect("leader spawn ok");
    assert_eq!(leader_init, OscRelayRole::Leader);
    assert_eq!(leader_runtime.bound_port, port);

    let (follower_handle, follower_init, _follower_runtime) = spawn_osc_listener(
        &cfg,
        "machirun-explorer-sub",
        follower_shared.clone(),
        |_| {},
        move |next_role| {
            if let Ok(mut guard) = follower_role_cb.lock() {
                *guard = next_role;
            }
        },
    )
    .await
    .expect("follower spawn ok");
    assert_eq!(follower_init, OscRelayRole::Follower);
    *follower_role.lock().expect("lock") = follower_init;

    let mut svc = OscService::with_config(cfg.clone());
    svc.set_running(cfg.clone(), leader_handle, leader_init, leader_runtime);
    assert!(svc.status(None, None).is_listening);
    assert_eq!(svc.status(None, None).bound_port, Some(port));
    assert_eq!(svc.status(None, None).relay_role, OscRelayRole::Leader);

    let taken_leader = svc.take_running().expect("leader handle");
    taken_leader.stop().await;

    let deadline = Instant::now() + Duration::from_millis(500);
    while *follower_role.lock().expect("lock") != OscRelayRole::Leader && Instant::now() < deadline
    {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(*follower_role.lock().expect("lock"), OscRelayRole::Leader);

    follower_handle.stop().await;
}
