//! ローカルループバック OSC 共有リレーサービスの単体テスト。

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

#[tokio::test]
async fn leader_and_follower_share_pose_packets_and_follower_promotes_on_yield() {
    let leader_pose = Arc::new(Mutex::new(None));
    let leader_time = Arc::new(Mutex::new(None));
    let leader = spawn_osc_listener_internal(
        "127.0.0.1",
        0,
        "machirun-navigator".to_string(),
        Arc::clone(&leader_pose),
        Arc::clone(&leader_time),
        |_| {},
    )
    .await
    .expect("Leader の起動に失敗");
    let port = leader.bound_port();
    assert_eq!(leader.relay_role(), OscRelayRole::Leader);

    let follower_pose = Arc::new(Mutex::new(None));
    let follower_time = Arc::new(Mutex::new(None));
    let follower = spawn_osc_listener_internal(
        "127.0.0.1",
        port,
        "machirun-explorer".to_string(),
        Arc::clone(&follower_pose),
        Arc::clone(&follower_time),
        |_| {},
    )
    .await
    .expect("Follower の起動に失敗");
    assert_eq!(follower.relay_role(), OscRelayRole::Follower);

    let sender = UdpSocket::bind("127.0.0.1:0")
        .await
        .expect("テスト送信ソケット作成失敗");
    let pose_bytes = encode_osc_message(
        OSC_ADDR_CAMERA_POSE,
        vec![
            OscType::Float(12.5),
            OscType::Float(1.0),
            OscType::Float(-8.25),
            OscType::Float(0.0),
            OscType::Float(45.0),
            OscType::Float(0.0),
        ],
    )
    .expect("Pose エンコード失敗");
    sender
        .send_to(&pose_bytes, format!("127.0.0.1:{port}"))
        .await
        .expect("Pose 送信失敗");

    let wait_deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let l_ok = leader_pose.lock().ok().and_then(|g| *g).is_some();
        let f_ok = follower_pose.lock().ok().and_then(|g| *g).is_some();
        if l_ok && f_ok {
            break;
        }
        assert!(
            Instant::now() < wait_deadline,
            "Leader/Follower 共有受信がタイムアウトしました"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let received = follower_pose.lock().ok().and_then(|g| *g).expect("pose");
    assert_eq!(received.x, 12.5);
    assert_eq!(received.z, -8.25);

    // Leader 停止時に yield を受けて Follower が自動で Leader へ昇格することを確認
    leader.stop().await;
    let promote_deadline = Instant::now() + Duration::from_secs(2);
    while follower.relay_role() != OscRelayRole::Leader {
        assert!(
            Instant::now() < promote_deadline,
            "Follower の Leader 自動昇格がタイムアウトしました"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    follower.stop().await;
}

#[tokio::test]
async fn returns_conflict_error_when_port_is_occupied_by_non_machirun_app() {
    let blocker = UdpSocket::bind("127.0.0.1:0")
        .await
        .expect("ダミー占有ソケット確保失敗");
    let port = blocker.local_addr().expect("ポート取得失敗").port();

    let err = spawn_osc_listener_internal(
        "127.0.0.1",
        port,
        "machirun-explorer".to_string(),
        Arc::new(Mutex::new(None)),
        Arc::new(Mutex::new(None)),
        |_| {},
    )
    .await;

    assert!(matches!(err, Err(ExplorerError::OscConflict(_))));
    let msg = err.err().expect("err").to_string();
    assert!(msg.contains("他のアプリ"));
    drop(blocker);
}

#[tokio::test]
async fn leader_forwards_arbitrary_non_control_payloads_to_raw_subscriber() {
    let leader = spawn_osc_listener_internal(
        "127.0.0.1",
        0,
        "machirun-explorer".to_string(),
        Arc::new(Mutex::new(None)),
        Arc::new(Mutex::new(None)),
        |_| {},
    )
    .await
    .expect("Leader の起動に失敗");
    let port = leader.bound_port();
    let leader_addr: SocketAddr = format!("127.0.0.1:{port}").parse().expect("addr");

    let sub = UdpSocket::bind("127.0.0.1:0").await.expect("sub bind");
    assert!(
        negotiate_subscription(&sub, leader_addr, "machirun-beluga", port)
            .await
            .is_some()
    );

    let custom_bytes = encode_osc_message("/avatar/parameters/Test", vec![OscType::Int(7)])
        .expect("custom encode");
    let sender = UdpSocket::bind("127.0.0.1:0").await.expect("sender bind");
    sender
        .send_to(&custom_bytes, leader_addr)
        .await
        .expect("custom send");

    let mut buf = [0u8; 512];
    let (len, _) = tokio::time::timeout(Duration::from_secs(1), sub.recv_from(&mut buf))
        .await
        .expect("forward timeout")
        .expect("recv");
    assert_eq!(&buf[..len], custom_bytes.as_slice());

    leader.stop().await;
}
