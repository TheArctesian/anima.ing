use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use base64::Engine as _;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;
use zeroize::Zeroizing;

use super::{HearError, NotReady, hear};

fn publish(folder: &Path, speech: &Value) {
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    let file = folder.join("voice.json");
    let text = json!({ "version": 1, "device": uuid::Uuid::now_v7(), "written": "2026-12-25T10:00:00Z",
        "speech": speech, "choice": { "state": "off", "reason": null, "server": null } });
    std::fs::write(&file, text.to_string()).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
}

fn key() -> String {
    base64::engine::general_purpose::STANDARD.encode([7_u8; 32])
}

fn started() -> String {
    let pid = std::process::id().to_string();
    let shown = std::process::Command::new("/bin/ps")
        .args(["-o", "lstart=", "-p", &pid])
        .env_clear()
        .output()
        .unwrap();
    String::from_utf8(shown.stdout).unwrap().trim().to_owned()
}

fn ready(port: u16, started: &str) -> Value {
    json!({ "state": "ready", "reason": null, "server": { "copy": uuid::Uuid::now_v7(), "runtime": "anima_speech",
        "port": port, "key": key(), "tree": { "processes": [{ "pid": std::process::id(), "started": started }] } } })
}

async fn listener() -> TcpListener {
    for port in 41900..42000 {
        if let Ok(listener) = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).await {
            return listener;
        }
    }
    panic!("no free port for the test");
}

/// Answers one request with `body` and gives the bytes that arrived.
async fn answer(listener: TcpListener, status: &str, body: &str) -> Vec<u8> {
    let (mut stream, _) = listener.accept().await.unwrap();
    let mut got = Vec::new();
    while !got.ends_with(&[1, 0, 2, 0]) {
        let mut part = [0; 1024];
        let count = stream.read(&mut part).await.unwrap();
        if count == 0 {
            return got;
        }
        got.extend_from_slice(&part[..count]);
    }
    let reply = format!(
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(reply.as_bytes()).await.unwrap();
    got
}

fn samples() -> Zeroizing<Vec<u8>> {
    Zeroizing::new(vec![1, 0, 2, 0])
}

#[tokio::test]
async fn the_recording_goes_to_the_listed_program_with_its_key_and_the_words_come_back() {
    let folder = tempfile::tempdir().unwrap();
    let listener = listener().await;
    publish(
        folder.path(),
        &ready(listener.local_addr().unwrap().port(), &started()),
    );
    let (heard, got) = tokio::join!(
        hear(folder.path(), samples()),
        answer(listener, "200 OK", r#"{"text":"Open notes."}"#)
    );
    assert_eq!(heard.unwrap().as_str(), "Open notes.");
    let request = String::from_utf8_lossy(&got).to_lowercase();
    assert!(request.starts_with("post /anima/v1/speech http/1.1"));
    assert!(request.contains(&format!("authorization: bearer {}", key().to_lowercase())));
}

#[tokio::test]
async fn a_program_that_the_daemon_did_not_start_gets_neither_the_key_nor_the_recording() {
    let folder = tempfile::tempdir().unwrap();
    let listener = listener().await;
    publish(
        folder.path(),
        &ready(
            listener.local_addr().unwrap().port(),
            "Mon Jan  1 00:00:00 2001",
        ),
    );
    let (heard, got) = tokio::join!(
        hear(folder.path(), samples()),
        answer(listener, "200 OK", "{}")
    );
    assert_eq!(heard.unwrap_err(), HearError::NoAnswer);
    assert_eq!(got, [] as [u8; 0]);
}

#[tokio::test]
async fn a_failure_of_the_model_says_which_one() {
    for (status, expected) in [
        ("413 Payload Too Large", HearError::TooLong),
        ("500 Internal Server Error", HearError::Failed),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let listener = listener().await;
        publish(
            folder.path(),
            &ready(listener.local_addr().unwrap().port(), &started()),
        );
        let (heard, _) = tokio::join!(
            hear(folder.path(), samples()),
            answer(listener, status, r#"{"error":{"code":"x"}}"#)
        );
        assert_eq!(heard.unwrap_err(), expected);
    }
}

#[tokio::test]
async fn a_model_that_is_not_ready_says_why_and_a_file_that_others_can_read_is_not_used() {
    let folder = tempfile::tempdir().unwrap();
    let refusal = async |speech: Value| {
        publish(folder.path(), &speech);
        hear(folder.path(), samples()).await.unwrap_err()
    };
    for (state, reason, expected) in [
        ("off", None, NotReady::Off),
        ("loading", None, NotReady::Loading),
        (
            "stopped",
            Some("memory_busy"),
            NotReady::Stopped("memory_busy".to_owned()),
        ),
        ("ready", None, NotReady::NoAnswer),
    ] {
        let speech = json!({ "state": state, "reason": reason, "server": null });
        assert_eq!(refusal(speech).await, HearError::NotReady(expected));
    }
    publish(
        folder.path(),
        &json!({ "state": "off", "reason": null, "server": null }),
    );
    let open = std::fs::Permissions::from_mode(0o644);
    std::fs::set_permissions(folder.path().join("voice.json"), open).unwrap();
    assert_eq!(super::ready(folder.path()), Err(NotReady::NoAnswer));
}
