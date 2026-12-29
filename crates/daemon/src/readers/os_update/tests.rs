//! R-905: the read of the status socket of Anima OS.

use chrono::{DateTime, Utc};
use tokio::{io::AsyncWriteExt as _, net::UnixListener};

use super::{Unreadable, read};
use crate::readers::os_socket::MOST_BYTES;

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_797_478_800, 0).unwrap()
}

/// A socket in a new folder that answers one connection with `answer`.
pub fn serving(answer: Vec<u8>) -> (tempfile::TempDir, std::path::PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("status.sock");
    let listener = UnixListener::bind(&path).unwrap();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        stream.write_all(&answer).await.ok();
    });
    (folder, path)
}

#[tokio::test]
async fn r_905_the_status_of_the_socket_gives_the_report() {
    let status = br#"{"ok":true,"value":{"phase":"current","installedVersion":"20261217033000"}}"#;
    let (_folder, path) = serving(status.to_vec());
    let report = read(&path, now()).await.unwrap().unwrap();
    assert_eq!(report.release.as_deref(), Some("20261217033000"));
}

#[tokio::test]
async fn r_905_no_socket_is_no_report() {
    let folder = tempfile::tempdir().unwrap();
    let missing = folder.path().join("status.sock");
    assert!(matches!(read(&missing, now()).await, Ok(None)));
}

/// LOG-007: a refused or broken status gives a fixed error, never the device's words.
#[tokio::test]
async fn r_905_a_refused_or_oversized_status_is_unreadable_with_a_fixed_text() {
    let refused = br#"{"ok":false,"error":"The retained update state is invalid at /persist/x"}"#;
    let (_folder, path) = serving(refused.to_vec());
    let error = read(&path, now()).await.unwrap_err();
    assert!(matches!(error, Unreadable::NoReport));
    assert!(!error.to_string().contains("persist"));

    let large = vec![b' '; usize::try_from(MOST_BYTES).unwrap() + 1];
    let (_folder, path) = serving(large);
    assert!(matches!(
        read(&path, now()).await,
        Err(Unreadable::TooLarge)
    ));

    let (_folder, path) = serving(b"not json".to_vec());
    assert!(matches!(
        read(&path, now()).await,
        Err(Unreadable::NoReport)
    ));
}
