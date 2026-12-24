//! The read, the check and the keeping of a daemon release (ROL-005 to ROL-011), against a release
//! host in the test. Keys are made by the reference minisign crate; no real key is read.

mod host;
mod kept;

use std::{path::Path, time::Duration};

use updater_signature::PublicKey;

use self::host::{Host, signed};
use super::version;
use crate::fleet::rollout::{
    Target,
    release::{FetchError, Kept, ReleaseHost, Shelf, Wanted, fetch},
};

const DAEMON: &[u8] = b"the bytes of anima-daemon, as far as the hub cares";

/// Long enough for a loopback host, short enough for a test that waits for it.
const DEADLINE: Duration = Duration::from_secs(2);

/// An empty folder.
const NO_NAME: [&str; 0] = [];

fn wanted(text: &str) -> Wanted {
    Wanted {
        version: version(text),
        target: Target::LinuxX8664,
    }
}

async fn fetched(
    host: &Host,
    text: &str,
    public: &PublicKey,
    shelf: &Shelf,
) -> Result<Kept, FetchError> {
    let http = reqwest::Client::new();
    let origin = host.origin();
    let release_host = ReleaseHost {
        http: &http,
        origin: &origin,
        deadline: DEADLINE,
    };
    fetch(release_host, wanted(text), public, shelf).await
}

/// The names in `folder`, without the lock file of the store (U11 F5), which is no release.
fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != ".lock")
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn rol_007_rol_008_a_signed_release_is_checked_and_kept_under_its_target_and_version() {
    let (key, public) = host::key();
    let host = Host::start(vec![signed(&key, "0.3.0", DAEMON)]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let kept = fetched(&host, "0.3.0", &public, &shelf).await.unwrap();
    assert_eq!(kept.release.version, version("0.3.0"));
    assert_eq!(kept.release.replaces_from, version("0.0.0"));
    assert!(!kept.restore_needed);
    assert_eq!(kept.size, DAEMON.len() as u64);
    assert_eq!(std::fs::read(&kept.file).unwrap(), DAEMON);
    let folder = root.path().join("linux-x86_64/0.3.0");
    assert_eq!(
        names_in(&folder),
        [
            "anima-daemon",
            "release-record.json",
            "release-record.json.sig"
        ]
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&kept.file), 0o600);
        assert_eq!(mode(&folder), 0o700);
    }
    assert_eq!(shelf.held(&public).unwrap(), [kept]);
}

#[tokio::test]
async fn rol_011_a_record_of_a_different_key_keeps_nothing_and_reads_no_program_file() {
    let (key, _) = host::key();
    let (_, other) = host::key();
    let host = Host::start(vec![signed(&key, "0.3.0", DAEMON)]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let refused = fetched(&host, "0.3.0", &other, &shelf).await.unwrap_err();
    assert_eq!(
        refused.to_string(),
        "the release is refused: record_signature"
    );
    assert_eq!(names_in(root.path()), NO_NAME);
    assert_eq!(
        host.asked(),
        ["release-record.json", "release-record.json.sig"]
    );
}

#[tokio::test]
async fn rol_010_a_program_file_that_the_record_does_not_name_keeps_nothing() {
    let (key, public) = host::key();
    let mut changed = signed(&key, "0.3.0", DAEMON);
    changed.file = b"the bytes of anima-daemon, as far as the hub carez".to_vec();
    let mut longer = signed(&key, "0.4.0", DAEMON);
    longer.file = [DAEMON, b" and more"].concat();
    let host = Host::start(vec![changed, longer]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    for text in ["0.3.0", "0.4.0"] {
        let refused = fetched(&host, text, &public, &shelf).await.unwrap_err();
        assert_eq!(refused.to_string(), "the release is refused: file_mismatch");
    }
    assert_eq!(names_in(root.path()), NO_NAME);
}

#[tokio::test]
async fn rol_010_a_record_for_a_different_version_is_refused() {
    let (key, public) = host::key();
    let mut moved = signed(&key, "0.3.0", DAEMON);
    moved.version = "0.4.0".to_owned();
    let host = Host::start(vec![moved]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let refused = fetched(&host, "0.4.0", &public, &shelf).await.unwrap_err();
    assert!(matches!(refused, FetchError::Refused(_)), "{refused}");
    assert_eq!(names_in(root.path()), NO_NAME);
}

#[tokio::test]
async fn a_body_past_its_limit_is_refused_as_it_arrives() {
    let (key, public) = host::key();
    let mut long_record = signed(&key, "0.3.0", DAEMON);
    long_record.record = vec![b' '; 64 * 1024 + 1];
    let mut long_signature = signed(&key, "0.4.0", DAEMON);
    long_signature.signature = "a".repeat(1025);
    let host = Host::start(vec![long_record, long_signature]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let record = fetched(&host, "0.3.0", &public, &shelf).await.unwrap_err();
    assert_eq!(
        record.to_string(),
        "the release is refused: record_mismatch"
    );
    let signature = fetched(&host, "0.4.0", &public, &shelf).await.unwrap_err();
    assert_eq!(
        signature.to_string(),
        "the release is refused: record_signature"
    );
}

#[tokio::test]
async fn a_release_that_the_host_does_not_hold_names_the_part_and_the_status() {
    let (_, public) = host::key();
    let host = Host::start(Vec::new()).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let missing = fetched(&host, "0.3.0", &public, &shelf).await.unwrap_err();
    assert_eq!(
        missing.to_string(),
        "the release host answered 404 for the record"
    );
}

#[tokio::test]
async fn an_origin_with_a_path_a_query_or_a_fragment_is_not_a_release_host() {
    let (_, public) = host::key();
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let http = reqwest::Client::new();
    for origin in [
        "https://releases.example/a",
        "https://releases.example/?x=1",
        "https://releases.example/#x",
        "not a url",
    ] {
        let host = ReleaseHost {
            http: &http,
            origin,
            deadline: DEADLINE,
        };
        let refused = fetch(host, wanted("0.3.0"), &public, &shelf)
            .await
            .unwrap_err();
        assert!(
            matches!(refused, FetchError::Address),
            "{origin}: {refused}"
        );
    }
}

#[test]
fn rol_007_the_public_key_in_the_program_is_the_key_of_the_application() {
    let config =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop/src-tauri/tauri.conf.json");
    let config: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(config).unwrap()).unwrap();
    let pubkey = config["plugins"]["updater"]["pubkey"].as_str().unwrap();
    assert_eq!(crate::fleet::rollout::release::PUBLIC_KEY, pubkey);
    crate::fleet::rollout::release::public_key().unwrap();
}

#[tokio::test]
async fn rol_011_a_host_that_stops_sending_the_file_passes_the_deadline_and_leaves_nothing() {
    let (key, public) = host::key();
    let mut release = signed(&key, "0.3.0", DAEMON);
    release.stall_file = true;
    let host = Host::start(vec![release]).await;
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let refused = fetched(&host, "0.3.0", &public, &shelf).await.unwrap_err();
    assert!(matches!(refused, FetchError::Late), "{refused}");
    assert_eq!(names_in(root.path()), NO_NAME);
}

#[test]
fn the_deadline_of_the_hub_lets_the_largest_file_come_at_150_kb_a_second() {
    let largest = release_record::MAX_FILE_BYTES;
    assert!(crate::fleet::rollout::release::FETCH_DEADLINE.as_secs() * 150_000 >= largest);
}
