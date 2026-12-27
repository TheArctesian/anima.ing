use std::{fs, path::Path, time::Duration};

use tempfile::TempDir;

use super::{super::tests::runs::stand_in, LinkError, Viewers};

const LONG: Duration = Duration::from_secs(5);

/// The link of `anima-link session`: its key, the address it hears, and then what `after` does.
fn link(folder: &TempDir, after: &str) -> std::path::PathBuf {
    let body = format!(
        r#"[ "$*" = "session -state {folder}" ] || exit 2
echo "$$" > "{folder}/pid"
echo nodekey:1a2b
read -r address || exit 1
echo "$address" > "{folder}/address"
{after}"#,
        folder = folder.path().display()
    );
    stand_in(folder.path(), &body)
}

#[cfg(target_os = "linux")]
fn runs(folder: &Path) -> bool {
    let pid = fs::read_to_string(folder.join("pid")).unwrap();
    // A process that ended and was not yet waited for is a zombie: it has no command line.
    fs::read(format!("/proc/{}/cmdline", pid.trim())).is_ok_and(|line| !line.is_empty())
}

#[cfg(target_os = "linux")]
async fn stops(folder: &Path) -> bool {
    for _ in 0..200 {
        if !runs(folder) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    false
}

#[tokio::test]
async fn k4_15_1_the_link_gives_a_key_and_then_the_port_of_the_session() {
    let folder = tempfile::tempdir().unwrap();
    let program = link(&folder, "echo 127.0.0.1:40123\nread -r end\n");
    let viewers = Viewers::default();

    let key = viewers.key(&program, folder.path()).await.unwrap();
    assert_eq!(key, "nodekey:1a2b");
    let port = viewers.open(&key, "a-secret-address", LONG).await.unwrap();

    assert_eq!(port, Some(40123));
    let heard = fs::read_to_string(folder.path().join("address")).unwrap();
    assert_eq!(heard, "a-secret-address\n");
    let again = viewers.open(&key, "a-secret-address", LONG).await;
    assert_eq!(again, Err(LinkError::Failed), "a key is for one session");
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn drs_011_a_link_with_no_direct_path_in_time_stops() {
    let folder = tempfile::tempdir().unwrap();
    let program = link(&folder, "read -r end\n");
    let viewers = Viewers::default();
    let key = viewers.key(&program, folder.path()).await.unwrap();
    assert!(runs(folder.path()));

    let port = viewers
        .open(&key, "address", Duration::from_millis(200))
        .await;

    assert_eq!(port, Ok(None));
    assert!(stops(folder.path()).await, "the link still runs");
}

#[tokio::test]
async fn drs_011_a_link_that_ends_or_says_a_strange_address_gives_no_port() {
    for after in ["exit 1", "echo 10.0.0.1:40123", "echo 127.0.0.1:0"] {
        let folder = tempfile::tempdir().unwrap();
        let viewers = Viewers::default();
        let key = viewers
            .key(&link(&folder, after), folder.path())
            .await
            .unwrap();
        assert_eq!(
            viewers.open(&key, "address", LONG).await,
            Ok(None),
            "{after}"
        );
    }
}

#[tokio::test]
async fn lnk_008_an_address_that_is_more_than_one_line_never_reaches_the_link() {
    let folder = tempfile::tempdir().unwrap();
    let viewers = Viewers::default();
    let key = viewers
        .key(&link(&folder, "exit 1"), folder.path())
        .await
        .unwrap();
    let opened = viewers.open(&key, "address\nmore", LONG).await;
    assert_eq!(opened, Err(LinkError::Failed));
    assert!(!folder.path().join("address").exists());
}
