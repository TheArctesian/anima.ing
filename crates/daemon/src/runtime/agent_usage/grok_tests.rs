//! The plan limit of Grok (AU-21, R-NEW-groklimits): the sign-in file is read with care, the token
//! goes only to the billing host with the headers of Grok, and no error holds it. Each server here
//! is local: the client resolves the billing host to it, so no request leaves the computer.

use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::{Arc, Mutex};

use agent_threads::drive::Private;
use chrono::{DateTime, Utc};
use daemon_core::agent_usage::Source;
use daemon_core::agent_usage::grok_billing::BILLING_HOST;
use daemon_core::agent_usage::grok_sign_in::{GrokSignIn, SIGN_IN_FILE};
use reqwest::Client;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use serde_json::json;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;

use super::grok::{GrokLimitError, account, ask, billing_request, client_builder, read_sign_in};

const MARKER: &str = "MARKER-7f3a9c-SECRET";

fn now() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-17T12:00:00Z")
        .expect("a time")
        .with_timezone(&Utc)
}

fn sign_in_text() -> String {
    json!({ "https://accounts.x.ai/sign-in": {
        "key": MARKER, "user_id": "u-41", "email": "person@example.com",
        "expires_at": "2026-12-24T12:00:00Z",
    }})
    .to_string()
}

/// A Grok folder whose `auth.json` holds `text` with `mode`.
fn grok_folder(text: &str, mode: u32) -> tempfile::TempDir {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join(SIGN_IN_FILE);
    std::fs::write(&file, text).expect("written");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).expect("a mode");
    folder
}

fn sign_in() -> GrokSignIn {
    GrokSignIn::parse(sign_in_text().as_bytes(), now()).expect("a sign-in")
}

/// What a local server got: the number of connections and the bytes of each.
type Heard = Arc<Mutex<Vec<Vec<u8>>>>;

/// A server of plain TCP that keeps what each connection sends and answers in plain HTTP, which
/// a client of HTTPS refuses.
async fn plain_server() -> (SocketAddr, Heard) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("an address");
    let heard: Heard = Arc::default();
    let kept = Arc::clone(&heard);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut bytes = vec![0; 4096];
            let read = stream.read(&mut bytes).await.unwrap_or(0);
            bytes.truncate(read);
            kept.lock().expect("a lock").push(bytes);
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\n{}")
                .await;
        }
    });
    (address, heard)
}

/// A server of TLS with its own certificate for the billing host, which answers each request
/// with `answer` and keeps the head of each request; with the client that trusts it.
async fn trusted_server(answer: &'static [u8]) -> (Client, Heard, SocketAddr) {
    let pair = rcgen::generate_simple_self_signed(vec![BILLING_HOST.into()]).expect("a pair");
    let der = pair.cert.der().to_vec();
    let key = PrivateKeyDer::Pkcs8(pair.signing_key.serialize_der().into());
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("versions")
        .with_no_client_auth()
        .with_single_cert(vec![CertificateDer::from(der.clone())], key)
        .expect("a config");
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("an address");
    let heard: Heard = Arc::default();
    let kept = Arc::clone(&heard);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let Ok(mut tls) = acceptor.accept(stream).await else {
                continue;
            };
            let mut asked = Vec::new();
            let mut byte = [0; 1];
            while !asked.ends_with(b"\r\n\r\n") && tls.read(&mut byte).await.unwrap_or(0) == 1 {
                asked.push(byte[0]);
            }
            kept.lock().expect("a lock").push(asked);
            let _ = tls.write_all(answer).await;
            let _ = tls.shutdown().await;
        }
    });
    let client = client_builder()
        .resolve(BILLING_HOST, address)
        .tls_built_in_root_certs(false)
        .add_root_certificate(reqwest::Certificate::from_der(&der).expect("a certificate"))
        .build()
        .expect("a client");
    (client, heard, address)
}

fn resolving_to(address: SocketAddr) -> Client {
    client_builder()
        .resolve(BILLING_HOST, address)
        .build()
        .expect("a client")
}

fn head_of(heard: &Heard) -> String {
    let heard = heard.lock().expect("a lock");
    String::from_utf8_lossy(heard.first().expect("one request")).to_lowercase()
}

#[test]
fn au_21_the_request_carries_the_grok_headers_and_goes_only_to_the_billing_host() {
    let request = billing_request(&Client::new(), sign_in().token()).expect("a request");
    let url = request.url();
    assert_eq!(
        (url.scheme(), url.host_str(), url.path(), url.query()),
        (
            "https",
            Some(BILLING_HOST),
            "/v1/billing",
            Some("format=credits")
        )
    );
    let headers = request.headers();
    let authorization = &headers["authorization"];
    assert_eq!(
        authorization.to_str().ok(),
        Some(format!("Bearer {MARKER}").as_str())
    );
    assert!(authorization.is_sensitive(), "the HTTP stack hides it");
    assert_eq!(headers["x-xai-token-auth"], "xai-grok-cli");
    assert_eq!(headers["x-grok-client-version"], "1.0.106");
    assert_eq!(headers["user-agent"], "grok-cli/1.0.106");
    assert!(
        !format!("{request:?}").contains(MARKER),
        "a request shows no token"
    );
}

#[tokio::test]
async fn au_21_no_request_when_the_sign_in_is_missing_a_link_too_large_or_open_to_others() {
    let (address, heard) = plain_server().await;
    let client = resolving_to(address);
    let missing = tempfile::tempdir().expect("a folder");
    let linked = tempfile::tempdir().expect("a folder");
    let real = grok_folder(&sign_in_text(), 0o600);
    std::os::unix::fs::symlink(
        real.path().join(SIGN_IN_FILE),
        linked.path().join(SIGN_IN_FILE),
    )
    .expect("a link");
    let large = grok_folder(
        &format!("{}{}", sign_in_text(), " ".repeat(64 * 1024)),
        0o600,
    );
    let open = grok_folder(&sign_in_text(), 0o644);
    let refused = |folder: &Path| read_sign_in(&folder.join(SIGN_IN_FILE), now()).err();
    assert!(matches!(
        refused(missing.path()),
        Some(GrokLimitError::NoSignInFile)
    ));
    for folder in [linked.path(), large.path(), open.path()] {
        let error = refused(folder).expect("refused");
        assert!(matches!(error, GrokLimitError::Refused), "{error:?}");
        assert!(!format!("{error} {error:?}").contains(MARKER));
        assert_eq!(account(&client, folder, now()).await, None);
    }
    assert_eq!(account(&client, missing.path(), now()).await, None);
    assert!(heard.lock().expect("a lock").is_empty(), "no connection");
}

#[tokio::test]
async fn au_21_a_failed_request_gives_the_account_with_no_limit_and_no_token_in_the_error() {
    let (address, heard) = plain_server().await;
    let client = resolving_to(address);
    let error = ask(&client, sign_in().token())
        .await
        .expect_err("plain HTTP is refused");
    assert!(matches!(error, GrokLimitError::NoAnswer), "{error:?}");
    assert!(!format!("{error} {error:?}").contains(MARKER));
    let folder = grok_folder(&sign_in_text(), 0o600);
    let grok = account(&client, folder.path(), now())
        .await
        .expect("the account of the sign-in");
    assert_eq!(grok.source, Source::Grok);
    assert_eq!(grok.facts.id.as_ref().map(Private::reveal), Some("u-41"));
    assert!(
        grok.facts.limits.is_empty(),
        "a failed request gives no limit"
    );
    let heard = heard.lock().expect("a lock");
    assert_eq!(heard.len(), 2, "one connection for each ask");
    assert!(
        heard
            .iter()
            .all(|bytes| !String::from_utf8_lossy(bytes).contains(MARKER)),
        "the token is not sent before TLS"
    );
}

#[tokio::test]
async fn au_21_a_server_whose_certificate_the_system_does_not_trust_gets_no_token() {
    let (_, heard, address) = trusted_server(b"HTTP/1.1 200 OK\r\n\r\n").await;
    // The client of the daemon, which trusts only the Mozilla web roots built into it.
    let error = ask(&resolving_to(address), sign_in().token())
        .await
        .expect_err("refused");
    assert!(matches!(error, GrokLimitError::NoAnswer), "{error:?}");
    assert!(!format!("{error} {error:?}").contains(MARKER));
    assert!(
        heard.lock().expect("a lock").is_empty(),
        "no request after a refused handshake"
    );
}

#[tokio::test]
async fn au_21_the_answer_of_the_billing_host_gives_the_weekly_limit() {
    let (client, heard, _) = trusted_server(
        concat!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n",
            r#"{"config":{"creditUsagePercent":37.2,"currentPeriod":{"type":"USAGE_PERIOD_TYPE_WEEKLY","#,
            r#""start":"2026-12-14T00:00:00Z","end":"2026-12-21T00:00:00Z"}}}"#,
        )
        .as_bytes(),
    )
    .await;
    let limit = ask(&client, sign_in().token()).await.expect("a limit");
    assert_eq!(
        (limit.window.as_str(), limit.used_percent),
        ("weekly", Some(37))
    );
    let end = DateTime::parse_from_rfc3339("2026-12-21T00:00:00Z").expect("a time");
    assert_eq!(
        limit.resets_at,
        Some(end.timestamp()),
        "the end of the period"
    );
    let asked = head_of(&heard);
    assert!(
        asked.starts_with("get /v1/billing?format=credits http/1.1\r\n"),
        "{asked}"
    );
    assert!(asked.contains(&format!("authorization: bearer {}", MARKER.to_lowercase())));
    assert!(asked.contains("x-xai-token-auth: xai-grok-cli"));
    assert!(asked.contains("x-grok-client-version: 1.0.106"));
    assert!(asked.contains(&format!("host: {BILLING_HOST}")));
}

#[tokio::test]
async fn au_21_a_redirect_is_not_followed_and_a_large_answer_is_not_read() {
    let (client, heard, _) = trusted_server(
        b"HTTP/1.1 302 Found\r\nlocation: https://example.com/steal\r\ncontent-length: 0\r\n\r\n",
    )
    .await;
    let error = ask(&client, sign_in().token()).await.expect_err("refused");
    assert!(matches!(error, GrokLimitError::Status(302)), "{error:?}");
    assert_eq!(heard.lock().expect("a lock").len(), 1, "no second request");
    let large: &'static [u8] = Box::leak(
        format!(
            "HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n{{\"config\":{{\"pad\":\"{}\"}}}}",
            "x".repeat(70 * 1024)
        )
        .into_bytes()
        .into_boxed_slice(),
    );
    let (client, _, _) = trusted_server(large).await;
    let error = ask(&client, sign_in().token()).await.expect_err("refused");
    assert!(matches!(error, GrokLimitError::TooLarge), "{error:?}");
}

#[tokio::test]
async fn au_21_the_grok_account_goes_to_the_hub_as_its_key_and_its_plan_limit_only() {
    use crate::push::accounts::{HubTakes, outgoing};
    use daemon_core::agent_usage::account::account_key;

    let (client, _, _) = trusted_server(
        b"HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n{\"config\":{\"creditUsagePercent\":12,\"currentPeriod\":{\"type\":\"USAGE_PERIOD_TYPE_MONTHLY\",\"end\":\"2027-01-01T00:00:00Z\"}}}",
    )
    .await;
    let folder = grok_folder(&sign_in_text(), 0o600);
    let grok = account(&client, folder.path(), now())
        .await
        .expect("the account");
    let salt = [9; 32];
    let sent = outgoing(Some(&salt), HubTakes::default(), &[grok]);
    let text = serde_json::to_string(&sent).expect("json");
    assert!(!text.contains(MARKER), "no token in the batch: {text}");
    assert!(!text.contains("u-41"), "no identifier in the batch: {text}");
    let sent = serde_json::to_value(&sent).expect("json");
    assert_eq!(
        sent,
        json!([{
            "source": "grok",
            "key": account_key(&salt, Source::Grok, "u-41"),
            "address": "person@example.com",
            "limits": [{ "window": "monthly", "usedPercent": 12, "resetsAt": "2027-01-01T00:00:00Z", "reached": false }],
        }])
    );
}
