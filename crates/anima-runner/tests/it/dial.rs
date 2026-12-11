//! K12 Sections 4.1 and 4.2: the supervisor dials the socket of the hub, checks its user and its
//! proof.

use anima_runner::supervisor::{DialError, dial};
use anima_runner_channel::{
    handshake::{self, Distrust},
    message::Version,
    proof::Token,
};
use base64::Engine as _;
use tokio::net::UnixListener;

fn token(byte: u8) -> Token {
    let text = base64::engine::general_purpose::STANDARD.encode([byte; 32]);
    Token::from_file_text(text.as_bytes()).expect("a token")
}

fn version() -> Version {
    Version::new("0.9.3").expect("a version")
}

fn hub(token_byte: u8) -> (tempfile::TempDir, std::path::PathBuf) {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("runner.sock");
    let listener = UnixListener::bind(&path).expect("bound");
    tokio::spawn(async move {
        if let Ok((mut stream, _)) = listener.accept().await {
            drop(handshake::admit(&mut stream, &token(token_byte), &version()).await);
        }
    });
    (folder, path)
}

#[tokio::test]
async fn k12_4_2_the_supervisor_trusts_a_hub_of_its_user_with_the_token() {
    let me = rustix::process::getuid().as_raw();
    let (_folder, path) = hub(1);
    let (_, hub_version) = dial(&path, me, &token(1), &version())
        .await
        .expect("a channel");
    assert_eq!(hub_version.as_str(), "0.9.3");
}

#[tokio::test]
async fn k12_4_2_a_peer_of_another_user_is_refused_before_a_byte() {
    let me = rustix::process::getuid().as_raw();
    let (_folder, path) = hub(1);
    let refused = dial(&path, me + 1, &token(1), &version()).await;
    assert!(matches!(refused, Err(DialError::Distrust(Distrust::Peer))));
}

#[tokio::test]
async fn k12_4_2_a_hub_with_a_different_token_is_not_trusted() {
    let me = rustix::process::getuid().as_raw();
    let (_folder, path) = hub(2);
    let refused = dial(&path, me, &token(1), &version()).await;
    assert!(
        matches!(refused, Err(DialError::Distrust(_))),
        "{refused:?}"
    );
}

#[tokio::test]
async fn k12_4_4_no_socket_is_a_dial_that_fails() {
    let folder = tempfile::tempdir().expect("a folder");
    let refused = dial(&folder.path().join("none.sock"), 0, &token(1), &version()).await;
    assert!(matches!(refused, Err(DialError::Socket(_))));
}
