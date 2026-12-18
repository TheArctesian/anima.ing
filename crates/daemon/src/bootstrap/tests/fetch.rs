//! The fetch of a release by the account of the daemon, against a fake hub that speaks the routes
//! of K8 Section 8.3 and a fake release host; root's check of the fetched folder (U28; ROL-008,
//! ROL-010, ROL-011; the operator's answer on the report of U28).

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use daemon_core::wire::{DaemonToken, ReleaseRecord, UpdateRequest};
use proptest::prelude::*;
use release_record::{Refusal as RecordRefusal, Target};
use reqwest::Url;

use super::{NEW_PROGRAM, VERSION, key, release, version};
use crate::bootstrap::release::fetch::{self, FetchError, Source};
use crate::bootstrap::release::{ReleaseError, ReleaseFolder};
use crate::config::home::Home;
use crate::hub::HubClient;
use crate::update::ReleaseKeys;

/// What the fake hub does with the routes.
#[derive(Clone, Copy)]
enum Hub {
    Gives,
    /// The answer of today's hub to a daemon with no update function (K8 Section 8.3).
    NoRelease,
    /// Gives a program other than the one that the record names.
    ChangedFile,
}

struct Served {
    public: updater_signature::PublicKey,
    bearers: Arc<Mutex<Vec<String>>>,
    _release: tempfile::TempDir,
}

fn token() -> DaemonToken {
    DaemonToken::from_random([28; 32])
}

async fn serve(router: Router) -> Url {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    Url::parse(&format!("http://{address}/")).unwrap()
}

/// A signed release in a folder of its own, with its public key.
fn signed() -> (tempfile::TempDir, updater_signature::PublicKey) {
    let folder = tempfile::tempdir().unwrap();
    let public = release(folder.path(), &key(), NEW_PROGRAM);
    (folder, public)
}

async fn fake_hub(hub: Hub, folder: &Path) -> (Url, Arc<Mutex<Vec<String>>>) {
    let record = std::fs::read(folder.join("release-record.json")).unwrap();
    let signature = std::fs::read_to_string(folder.join("release-record.json.sig")).unwrap();
    let bearers = Arc::new(Mutex::new(Vec::new()));
    let seen = bearers.clone();
    let answer = move |headers: HeaderMap, body: Bytes, file: bool| {
        let asked: UpdateRequest = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            (asked.version.as_str(), asked.target.as_str()),
            (VERSION, "linux-x86_64")
        );
        let bearer = headers["authorization"].to_str().unwrap().to_owned();
        seen.lock().unwrap().push(bearer);
        match (hub, file) {
            (Hub::NoRelease, _) => (
                StatusCode::NOT_FOUND,
                r#"{"error":"NO_RELEASE"}"#.as_bytes().to_vec(),
            ),
            (_, false) => (
                StatusCode::OK,
                serde_json::to_vec(&ReleaseRecord::new(&record, &signature).unwrap()).unwrap(),
            ),
            (Hub::ChangedFile, true) => (StatusCode::OK, b"#!/bin/sh\n# changed\n".to_vec()),
            (Hub::Gives, true) => (StatusCode::OK, NEW_PROGRAM.to_vec()),
        }
    };
    let (for_record, for_file) = (answer.clone(), answer);
    let router = Router::new()
        .route(
            "/daemon/v1/update/record",
            post(move |headers, body| async move { for_record(headers, body, false) }),
        )
        .route(
            "/daemon/v1/update/file",
            post(move |headers, body| async move { for_file(headers, body, true) }),
        );
    (serve(router).await, bearers)
}

async fn from_hub(hub: Hub) -> (Served, tempfile::TempDir, Result<(), FetchError>) {
    let (release_folder, public) = signed();
    let (base, bearers) = fake_hub(hub, release_folder.path()).await;
    let client = HubClient::new(base, Duration::from_secs(5)).unwrap();
    let into = tempfile::tempdir().unwrap();
    let asked = UpdateRequest {
        version: VERSION.to_owned(),
        target: "linux-x86_64".to_owned(),
    };
    let fetched = fetch::with_hub(&client, &token(), &asked, into.path()).await;
    let served = Served {
        public,
        bearers,
        _release: release_folder,
    };
    (served, into, fetched)
}

#[tokio::test]
async fn u28_the_release_from_the_hub_is_fetched_with_the_daemon_token_and_checked_by_root() {
    let (served, into, fetched) = from_hub(Hub::Gives).await;
    fetched.unwrap();
    let expected = format!("Bearer {}", token().expose());
    assert_eq!(
        *served.bearers.lock().unwrap(),
        [expected.clone(), expected]
    );
    // The folder holds the three files of the release and nothing of the enrolment.
    let mut names: Vec<_> = std::fs::read_dir(into.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "anima-daemon",
            "release-record.json",
            "release-record.json.sig"
        ]
    );
    let folder = ReleaseFolder {
        folder: into.path().to_owned(),
        version: version(VERSION),
    };
    let checked = folder
        .verify(
            &ReleaseKeys::new(vec![served.public]),
            Target::LinuxX8664,
            None,
        )
        .unwrap();
    let staged = tempfile::tempdir().unwrap();
    folder
        .stage(&checked, &staged.path().join("anima-daemon"))
        .unwrap();
}

#[tokio::test]
async fn u28_a_hub_that_gives_no_release_to_a_legacy_daemon_says_so_and_fetches_nothing() {
    let (_served, into, fetched) = from_hub(Hub::NoRelease).await;
    assert_eq!(fetched, Err(FetchError::NoRelease));
    assert!(
        FetchError::NoRelease
            .to_string()
            .contains("--from-release-host")
    );
    assert_eq!(std::fs::read_dir(into.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn u28_rol_011_a_file_from_the_hub_that_is_not_the_file_of_the_record_is_refused_by_root() {
    let (served, into, fetched) = from_hub(Hub::ChangedFile).await;
    fetched.unwrap();
    let folder = ReleaseFolder {
        folder: into.path().to_owned(),
        version: version(VERSION),
    };
    let checked = folder
        .verify(
            &ReleaseKeys::new(vec![served.public]),
            Target::LinuxX8664,
            None,
        )
        .unwrap();
    let staged = tempfile::tempdir().unwrap();
    assert!(matches!(
        folder.stage(&checked, &staged.path().join("anima-daemon")),
        Err(ReleaseError::Refused(RecordRefusal::FileMismatch))
    ));
    let (_, foreign) = signed();
    assert!(matches!(
        folder.verify(&ReleaseKeys::new(vec![foreign]), Target::LinuxX8664, None),
        Err(ReleaseError::Refused(RecordRefusal::RecordSignature))
    ));
}

#[tokio::test]
async fn u28_the_release_host_gives_the_three_files_and_a_redirect_is_not_followed() {
    let (release_folder, public) = signed();
    let files = release_folder.path().to_owned();
    let router = Router::new()
        .route(
            "/linux-x86_64/0.9.0/{name}",
            get(
                move |axum::extract::Path(name): axum::extract::Path<String>| {
                    let files = files.clone();
                    async move { std::fs::read(files.join(name)).unwrap().into_response() }
                },
            ),
        )
        .route(
            "/linux-x86_64/0.9.1/{name}",
            get(|| async { (StatusCode::FOUND, [("location", "/linux-x86_64/0.9.0/x")]) }),
        );
    let base = serve(router).await;
    let home = Home::at(tempfile::tempdir().unwrap().keep());
    let into = tempfile::tempdir().unwrap();
    let asked = |version: &str| UpdateRequest {
        version: version.to_owned(),
        target: "linux-x86_64".to_owned(),
    };
    let source = Source::ReleaseHost(base);
    fetch::fetch(&source, &home, &asked(VERSION), into.path())
        .await
        .unwrap();
    let folder = ReleaseFolder {
        folder: into.path().to_owned(),
        version: version(VERSION),
    };
    let checked = folder
        .verify(&ReleaseKeys::new(vec![public]), Target::LinuxX8664, None)
        .unwrap();
    assert_eq!(checked.file.name, "anima-daemon");
    let moved = tempfile::tempdir().unwrap();
    assert_eq!(
        fetch::fetch(&source, &home, &asked("0.9.1"), moved.path()).await,
        Err(FetchError::Network)
    );
}

#[tokio::test]
async fn u28_a_daemon_with_no_enrolment_sends_nothing() {
    let home = tempfile::tempdir().unwrap();
    std::fs::set_permissions(
        home.path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .unwrap();
    let into = tempfile::tempdir().unwrap();
    let asked = UpdateRequest {
        version: VERSION.to_owned(),
        target: "linux-x86_64".to_owned(),
    };
    let home = Home::at(home.path().to_owned());
    assert_eq!(
        fetch::fetch(&Source::Hub, &home, &asked, into.path()).await,
        Err(FetchError::NotEnrolled)
    );
}

#[test]
fn u28_each_fetch_error_survives_the_exit_status_of_the_fetch_process() {
    for error in [
        FetchError::NotEnrolled,
        FetchError::NoRelease,
        FetchError::Token,
        FetchError::Network,
        FetchError::Write,
    ] {
        assert_eq!(FetchError::of_status(error.status()), error);
        assert_ne!(error.status(), 0);
    }
    assert_eq!(FetchError::of_status(1), FetchError::Network);
}

#[test]
fn u28_the_program_name_of_a_record_is_one_plain_name() {
    let record = |name: &str| {
        serde_json::to_vec(&serde_json::json!({
            "files": [{"name": name, "program": "anima-daemon"}]
        }))
        .unwrap()
    };
    assert_eq!(
        fetch::program_name(&record("anima-daemon")).as_deref(),
        Some("anima-daemon")
    );
    for hostile in ["", ".", "..", "../etc/passwd", "a/b", "/abs", "a\0b"] {
        assert_eq!(fetch::program_name(&record(hostile)), None, "{hostile:?}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn u28_no_record_gives_a_program_name_that_leaves_the_folder(bytes in proptest::collection::vec(any::<u8>(), 0..512), name in ".{0,140}") {
        let _ = fetch::program_name(&bytes);
        let record = serde_json::to_vec(&serde_json::json!({"files": [{"name": name, "program": "anima-daemon"}]})).unwrap();
        if let Some(found) = fetch::program_name(&record) {
            prop_assert!(!found.contains('/') && found != "." && found != ".." && !found.is_empty());
            prop_assert!(found.len() <= 128);
        }
    }
}
