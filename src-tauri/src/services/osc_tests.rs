//! Explorer ループバック OSC 共存リレー・30Hz 通知・送信元認証・不要トラフィック遮断テスト。

use super::*;
use crate::services::osc_protocol::{
    DecodedOscDatagram, RelayControl, decode_incoming_datagram, encode_osc_message,
    encode_relay_sub, encode_relay_unsub, encode_relay_yield,
};
use rosc::OscType;
use std::time::{Duration, Instant};

#[test]
fn validate_and_filter_packets() {
    assert_eq!(
        validate_osc_config(OscConfig {
            host: "localhost".to_string(),
            recv_port: 9001,
        })
        .unwrap()
        .host,
        "127.0.0.1"
    );
    assert!(
        validate_osc_config(OscConfig {
            host: "0.0.0.0".to_string(),
            recv_port: 9001,
        })
        .is_err()
    );
    let avatar =
        encode_osc_message("/avatar/parameters/Velocity", vec![OscType::Float(1.0)]).unwrap();
    assert!(decode_incoming_datagram(&avatar).is_none());
    assert_eq!(
        decode_incoming_datagram(&encode_relay_unsub(77, "machirun-explorer").unwrap()),
        Some(DecodedOscDatagram::Control(RelayControl::Unsub {
            nonce: Some(77),
            app_id: "machirun-explorer".to_string(),
        }))
    );
    assert_eq!(
        decode_incoming_datagram(&encode_relay_yield(9001, 88).unwrap()),
        Some(DecodedOscDatagram::Control(RelayControl::Yield {
            leader_port: 9001,
            nonce: Some(88),
        }))
    );

    // 混在バンドルでは /avatar/parameters/* を除去して /usercamera/* のみ抽出再符号化される
    let mixed = rosc::encoder::encode(&rosc::OscPacket::Bundle(rosc::OscBundle {
        timetag: rosc::OscTime {
            seconds: 0,
            fractional: 1,
        },
        content: vec![
            rosc::OscPacket::Message(rosc::OscMessage {
                addr: "/avatar/parameters/VelocityZ".to_string(),
                args: vec![OscType::Float(9.5)],
            }),
            rosc::OscPacket::Message(rosc::OscMessage {
                addr: OSC_ADDR_CAMERA_POSE.to_string(),
                args: vec![
                    OscType::Float(7.0),
                    OscType::Float(8.0),
                    OscType::Float(9.0),
                    OscType::Float(0.0),
                    OscType::Float(270.0),
                    OscType::Float(0.0),
                ],
            }),
        ],
    }))
    .unwrap();
    match decode_incoming_datagram(&mixed) {
        Some(DecodedOscDatagram::UserCamera {
            latest_pose: Some(p),
            sanitized_payload: Some(bytes),
        }) => {
            assert_eq!(p.x, 7.0);
            let (_, reparsed) = rosc::decoder::decode_udp(&bytes).unwrap();
            let rosc::OscPacket::Bundle(b) = reparsed else {
                panic!("bundle expected");
            };
            assert_eq!(b.content.len(), 1);
            match &b.content[0] {
                rosc::OscPacket::Message(m) => assert_eq!(m.addr, OSC_ADDR_CAMERA_POSE),
                _ => panic!("message expected"),
            }
        }
        other => panic!("expected sanitized UserCamera, got {other:?}"),
    }
}

#[tokio::test]
async fn relay_isolates_unsub_drops_avatar_and_promotes_on_yield() {
    let probe = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    let cfg = OscConfig {
        host: "127.0.0.1".to_string(),
        recv_port: port,
    };
    let leader_addr = SocketAddr::from(([127, 0, 0, 1], port));
    let l_pose = Arc::new(Mutex::new(None));
    let f_pose = Arc::new(Mutex::new(None));

    let leader = spawn_osc_listener_with_app_id(
        &cfg,
        "machirun-explorer",
        Arc::clone(&l_pose),
        Arc::new(Mutex::new(None)),
        |_| {},
    )
    .await
    .unwrap();
    let follower = spawn_osc_listener_with_app_id(
        &cfg,
        "machirun-explorer-sub",
        Arc::clone(&f_pose),
        Arc::new(Mutex::new(None)),
        |_| {},
    )
    .await
    .unwrap();
    assert_eq!(leader.relay_role(), OscRelayRole::Leader);
    assert_eq!(follower.relay_role(), OscRelayRole::Follower);

    let sub1 = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let sub2 = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let mut buf = [0u8; 1024];
    sub1.send_to(&encode_relay_sub(11, "same-app").unwrap(), leader_addr)
        .await
        .unwrap();
    let (_, src1) = tokio::time::timeout(Duration::from_millis(200), sub1.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(src1, leader_addr);
    sub2.send_to(&encode_relay_sub(22, "same-app").unwrap(), leader_addr)
        .await
        .unwrap();
    let _ = tokio::time::timeout(Duration::from_millis(200), sub2.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    sub1.send_to(&encode_relay_unsub(11, "same-app").unwrap(), leader_addr)
        .await
        .unwrap();
    sub1.send_to(&encode_relay_unsub(22, "same-app").unwrap(), leader_addr)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(30)).await;

    let sender = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    sender
        .send_to(
            &encode_osc_message("/avatar/parameters/Foo", vec![OscType::Int(1)]).unwrap(),
            leader_addr,
        )
        .await
        .unwrap();
    assert!(
        tokio::time::timeout(Duration::from_millis(50), sub2.recv_from(&mut buf))
            .await
            .is_err()
    );

    let pose = encode_osc_message(
        OSC_ADDR_CAMERA_POSE,
        vec![
            OscType::Float(5.0),
            OscType::Float(6.0),
            OscType::Float(7.0),
            OscType::Float(0.0),
            OscType::Float(90.0),
            OscType::Float(0.0),
        ],
    )
    .unwrap();
    sender.send_to(&pose, leader_addr).await.unwrap();
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert_eq!(l_pose.lock().unwrap().map(|p| p.x), Some(5.0));
    assert_eq!(f_pose.lock().unwrap().map(|p| p.z), Some(7.0));
    let _ = leader.bound_port;

    leader.stop().await;
    let deadline = Instant::now() + Duration::from_millis(500);
    while follower.relay_role() != OscRelayRole::Leader && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(follower.relay_role(), OscRelayRole::Leader);
    follower.stop().await;
}
