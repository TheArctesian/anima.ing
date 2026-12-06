//! Exercise the node's authenticated selection client without a device or an external hub.

use std::{fs::Permissions, os::unix::fs::PermissionsExt as _};

use chrono::{DateTime, Utc};
use daemon_core::{
    phone_selection::{Offered, Rechecked},
    wire::DevicePlatform,
};
use serde_json::{Value, json};
use tokio::net::{UnixListener, UnixStream};
use tokio_tungstenite::{
    WebSocketStream, accept_hdr_async,
    tungstenite::{
        handshake::server::{Request, Response},
        http::{
            HeaderValue, Method,
            header::{AUTHORIZATION, SEC_WEBSOCKET_PROTOCOL},
        },
    },
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::*;
use crate::{
    config::private_file::running_user,
    hub::peer::{Expected, Program},
};

const SELECTION: Uuid = Uuid::from_u128(1);
const PHONE: Uuid = Uuid::from_u128(2);
const NONCE: Uuid = Uuid::from_u128(3);
const PHONE_PATH: &str = "/work/v1/test-phone-selection";
const PHONE_PROTOCOL: &str = "anima-phone-selection.v1";

fn private_relay() -> (tempfile::TempDir, UnixListener, HubClient) {
    let directory = tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir()
        .expect("private relay directory");
    let path = directory.path().join("link.sock");
    let listener = UnixListener::bind(&path).expect("bind relay");
    let expected = Expected {
        user: running_user().expect("fixture owner"),
        program: Program::OfTheUser,
    };
    let hub =
        HubClient::over_link_to(&path, TIMEOUT, expected).expect("authenticated relay settings");
    (directory, listener, hub)
}

#[expect(
    clippy::result_large_err,
    reason = "Tungstenite fixes the test handshake callback error type"
)]
async fn upgrade(
    listener: UnixListener,
    bearer: Zeroizing<String>,
    protocol: &'static str,
) -> WebSocketStream<UnixStream> {
    let (stream, _) = listener.accept().await.expect("node joins relay");
    accept_hdr_async(stream, move |request: &Request, mut response: Response| {
        assert_eq!(request.method(), Method::GET);
        assert_eq!(request.uri().path_and_query().unwrap().as_str(), PHONE_PATH);
        assert!(
            request
                .headers()
                .get(AUTHORIZATION)
                .is_some_and(|value| value.as_bytes() == bearer.as_bytes())
        );
        assert_eq!(request.headers()[SEC_WEBSOCKET_PROTOCOL], PHONE_PROTOCOL);
        response
            .headers_mut()
            .insert(SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(protocol));
        Ok(response)
    })
    .await
    .expect("local relay handshake")
}

async fn read_json(peer: &mut WebSocketStream<UnixStream>) -> Value {
    let Message::Text(frame) = peer
        .next()
        .await
        .expect("node frame")
        .expect("valid node frame")
    else {
        panic!("expected text");
    };
    serde_json::from_str(frame.as_str()).expect("valid node JSON")
}

async fn synthetic_hub(mut peer: WebSocketStream<UnixStream>, expires_at: DateTime<Utc>) {
    assert_eq!(
        read_json(&mut peer).await,
        json!({"selection": SELECTION, "phone": PHONE, "platform": "ios"})
    );
    peer.send(Message::text(
        json!({"state": "ready", "expires_at": expires_at}).to_string(),
    ))
    .await
    .unwrap();
    peer.send(Message::text(
        json!({"state": "check", "selection": SELECTION, "nonce": NONCE}).to_string(),
    ))
    .await
    .unwrap();
    assert_eq!(
        read_json(&mut peer).await,
        json!({"nonce": NONCE, "eligible": false})
    );
    peer.send(Message::text(r#"{"state":"done","enrolled":false}"#))
        .await
        .unwrap();
    peer.send(Message::text(
        r#"{"state":"done","enrolled":true,"unverified":true}"#,
    ))
    .await
    .unwrap();
}

#[tokio::test]
async fn opaque_ios_offer_and_bound_recheck_use_the_approved_node_protocol() {
    let (_directory, listener, hub) = private_relay();
    let token = DaemonToken::from_random([81; 32]);
    let bearer = Zeroizing::new(format!("Bearer {}", token.expose()));
    let expires_at = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
    let peer = async move {
        let socket = upgrade(listener, bearer, PHONE_PROTOCOL).await;
        synthetic_hub(socket, expires_at).await;
    };
    let server = tokio::spawn(peer);
    let mut selection = hub
        .open_phone_selection(&token)
        .await
        .expect("approved phone channel");
    selection
        .send(&Offered {
            selection: SELECTION,
            phone: PHONE,
            platform: DevicePlatform::Ios,
        })
        .await
        .unwrap();
    assert_eq!(
        selection.receive().await.unwrap(),
        HubReply::Ready { expires_at }
    );
    assert_eq!(
        selection.receive().await.unwrap(),
        HubReply::Check {
            selection: SELECTION,
            nonce: NONCE
        }
    );
    selection
        .send(&Rechecked {
            nonce: NONCE,
            eligible: false,
        })
        .await
        .unwrap();
    assert_eq!(
        selection.receive().await.unwrap(),
        HubReply::Done { enrolled: false }
    );
    assert!(matches!(
        selection.receive().await,
        Err(PhoneError::Exchange)
    ));
    server.await.unwrap();
}

#[tokio::test]
async fn any_other_upgrade_protocol_keeps_the_selection_unusable() {
    let (_directory, listener, hub) = private_relay();
    let token = DaemonToken::from_random([82; 32]);
    let bearer = Zeroizing::new(format!("Bearer {}", token.expose()));
    let server = tokio::spawn(async move {
        let mut peer = upgrade(listener, bearer, "anima-device-screen-v1").await;
        assert!(!matches!(peer.next().await, Some(Ok(Message::Text(_)))));
    });
    assert!(matches!(
        hub.open_phone_selection(&token).await,
        Err(PhoneError::Exchange)
    ));
    server.await.unwrap();
}
