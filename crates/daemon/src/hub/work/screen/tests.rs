use std::{fs::Permissions, num::NonZeroU32, os::unix::fs::PermissionsExt as _, sync::Arc};

use reqwest::{Client, Url, redirect};
use rustls::{ServerConfig, pki_types::PrivatePkcs8KeyDer};
use tokio::{
    io::{AsyncRead, AsyncReadExt as _, AsyncWrite},
    net::{TcpListener, UnixListener},
};
use tokio_rustls::TlsAcceptor;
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

use super::*;
use crate::{
    config::private_file::running_user,
    hub::peer::{Expected, Program},
};

const PROTOCOL: &str = "anima-device-screen-v1";
const AUDIENCE: &str = r#"{"kind":"audience","viewers":1}"#;
const CONTROL: &str = r#"{"kind":"capture_permit","challenge":3}"#;
const FRAME: &str = r#"{"frame":4}"#;

fn private_link_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir()
        .expect("isolated link directory")
}

#[expect(
    clippy::result_large_err,
    reason = "Tungstenite fixes the test handshake callback error type"
)]
fn expected(
    lease: Uuid,
    token: &DaemonToken,
) -> impl FnOnce(
    &Request,
    Response,
) -> Result<Response, tokio_tungstenite::tungstenite::handshake::server::ErrorResponse>
+ use<> {
    let query = format!("lease={lease}&generation=1");
    let bearer = zeroize::Zeroizing::new(format!("Bearer {}", token.expose()));
    move |request, mut response| {
        assert_eq!(request.method(), Method::GET);
        assert_eq!(request.uri().path(), "/daemon/v3/device-screen");
        assert_eq!(request.uri().query(), Some(query.as_str()));
        assert!(
            request
                .headers()
                .get(AUTHORIZATION)
                .is_some_and(|value| value.as_bytes() == bearer.as_bytes())
        );
        assert_eq!(
            request.headers().get(SEC_WEBSOCKET_PROTOCOL),
            Some(&HeaderValue::from_static(PROTOCOL))
        );
        response
            .headers_mut()
            .insert(SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(PROTOCOL));
        Ok(response)
    }
}

async fn exchange<T: AsyncRead + AsyncWrite + Unpin>(mut socket: WebSocketStream<T>) {
    socket
        .send(Message::text(AUDIENCE))
        .await
        .expect("send audience");
    assert_eq!(
        socket
            .next()
            .await
            .expect("control")
            .expect("valid control"),
        Message::text(CONTROL)
    );
    assert_eq!(
        socket.next().await.expect("header").expect("valid header"),
        Message::text(FRAME)
    );
    assert_eq!(
        socket.next().await.expect("packet").expect("valid packet"),
        Message::binary(Bytes::from_static(b"avcc"))
    );
    socket
        .send(Message::binary(Bytes::from_static(b"unexpected")))
        .await
        .expect("send invalid frame");
}

async fn verify_round_trip(hub: &HubClient, token: &DaemonToken, lease: Uuid) {
    let mut screen = hub
        .open_device_screen(token, lease, NonZeroU32::MIN)
        .await
        .expect("authenticated screen");
    assert_eq!(
        screen.recv_text().await.expect("control result"),
        Some(Bytes::from_static(AUDIENCE.as_bytes()))
    );
    screen
        .send_text(CONTROL)
        .await
        .expect("send capture challenge");
    screen
        .publish(Some(FRAME), Bytes::from_static(b"avcc"))
        .await
        .expect("publish bounded frame");
    assert_eq!(
        screen.recv_text().await,
        Err(DeviceScreenSocketError::Protocol)
    );
}

#[tokio::test]
async fn k4_device_publisher_uses_the_authenticated_unix_relay() {
    let directory = private_link_dir();
    let path = directory.path().join("link.sock");
    let listener = UnixListener::bind(&path).expect("link socket");
    let expected_peer = Expected {
        user: running_user().expect("test user"),
        program: Program::OfTheUser,
    };
    let hub =
        HubClient::over_link_to(&path, TIMEOUT, expected_peer).expect("known relay configuration");
    let token = DaemonToken::from_random([49; 32]);
    let lease = Uuid::now_v7();
    let check = expected(lease, &token);
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("enrolled node");
        let socket = accept_hdr_async(stream, check)
            .await
            .expect("valid Unix upgrade");
        exchange(socket).await;
    });
    verify_round_trip(&hub, &token, lease).await;
    server.await.expect("relay observed the exchange");
}

#[tokio::test]
async fn k4_device_publisher_writes_no_bearer_to_the_wrong_unix_peer() {
    let directory = private_link_dir();
    let path = directory.path().join("link.sock");
    let listener = UnixListener::bind(&path).expect("link socket");
    let expected_peer = Expected {
        user: running_user().expect("test user") ^ 1,
        program: Program::OfTheUser,
    };
    let hub = HubClient::over_link_to(&path, TIMEOUT, expected_peer).expect("relay path");
    let token = DaemonToken::from_random([50; 32]);
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.expect("attempted link connection");
        let mut byte = [0_u8; 1];
        assert_eq!(stream.read(&mut byte).await.expect("peer closed"), 0);
    });
    let outcome = hub
        .open_device_screen(&token, Uuid::now_v7(), NonZeroU32::MIN)
        .await;
    assert!(matches!(outcome, Err(DeviceScreenSocketError::Peer)));
    server.await.expect("no request was written");
}

#[tokio::test]
async fn k4_device_publisher_upgrades_on_the_hubs_verified_https_client() {
    let host = "device-screen.test";
    let certificate = rcgen::generate_simple_self_signed(vec![host.into()]).expect("fixture key");
    let trusted =
        reqwest::Certificate::from_der(certificate.cert.der()).expect("fixture trust root");
    // The provider is named: a macOS build links both rustls back ends, so no process default exists.
    let tls =
        ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("fixture TLS versions")
            .with_no_client_auth()
            .with_single_cert(
                vec![certificate.cert.der().clone()],
                PrivatePkcs8KeyDer::from(certificate.signing_key.serialize_der()).into(),
            )
            .expect("fixture TLS server");
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("isolated HTTPS listener");
    let address = listener.local_addr().expect("listen address");
    let http = Client::builder()
        .redirect(redirect::Policy::none())
        .no_proxy()
        .add_root_certificate(trusted)
        .resolve(host, address)
        .timeout(TIMEOUT)
        .build()
        .expect("fixture HubClient verified HTTP setup");
    let base = Url::parse(&format!("https://{host}:{}/", address.port())).expect("fixture origin");
    let hub = HubClient {
        http,
        base,
        timeout: TIMEOUT,
        local: None,
    };
    let token = DaemonToken::from_random([51; 32]);
    let lease = Uuid::now_v7();
    let check = expected(lease, &token);
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("enrolled node");
        let stream = TlsAcceptor::from(Arc::new(tls))
            .accept(stream)
            .await
            .expect("authenticated TLS");
        let socket = accept_hdr_async(stream, check)
            .await
            .expect("valid HTTP/1.1 upgrade");
        exchange(socket).await;
    });
    verify_round_trip(&hub, &token, lease).await;
    server.await.expect("HTTPS relay saw the exchange");
}
