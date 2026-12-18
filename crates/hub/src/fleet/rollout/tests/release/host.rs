//! A release host on a loopback port that serves `<target>/<version>/<name>` from memory and records
//! the names that it was asked for.

use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::{Body, Bytes},
    extract::Path,
    http::StatusCode,
    routing::get,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use futures_util::StreamExt as _;
use release_record::{Database, FORMAT, File, Program, Record, Target};
use updater_signature::{PublicKey, SecretKey};

const TIME: u64 = 1_800_000_000;

/// The three files of one release as the host serves them; a test changes one to make it hostile.
#[derive(Clone)]
pub(super) struct Served {
    pub version: String,
    pub record: Vec<u8>,
    pub signature: String,
    pub file: Vec<u8>,
    /// The host sends the headers of the program file and then nothing more.
    pub stall_file: bool,
}

pub(super) fn key() -> (SecretKey, PublicKey) {
    let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let text = STANDARD.encode(pair.sk.to_box(None).unwrap().into_string());
    let key = SecretKey::from_key_file(text.as_bytes(), None).unwrap();
    let public = key.public_key();
    (key, public)
}

/// A release of `version` for `linux-x86_64` whose record names `daemon`, signed with `key`.
pub(super) fn signed(key: &SecretKey, version: &str, daemon: &[u8]) -> Served {
    let record = Record {
        format: FORMAT,
        version: version.parse().unwrap(),
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        target: Target::LinuxX8664,
        replaces_from: "0.0.0".parse().unwrap(),
        database: Database::Compatible,
        files: vec![File::of(Program::Daemon, daemon)],
    };
    let (record, signature) = release_record::sign(&record, key, TIME).unwrap();
    Served {
        version: version.to_owned(),
        record,
        signature,
        file: daemon.to_vec(),
        stall_file: false,
    }
}

pub(super) struct Host {
    origin: String,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Host {
    pub(super) async fn start(releases: Vec<Served>) -> Self {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&asked);
        let releases = Arc::new(releases);
        let route = move |Path((target, version, name)): Path<(String, String, String)>| {
            let releases = Arc::clone(&releases);
            let seen = Arc::clone(&seen);
            async move {
                seen.lock().unwrap().push(name.clone());
                let release = releases
                    .iter()
                    .find(|release| target == "linux-x86_64" && release.version == version);
                let body = release.and_then(|release| match name.as_str() {
                    "release-record.json" => Some(Body::from(release.record.clone())),
                    "release-record.json.sig" => {
                        Some(Body::from(release.signature.clone().into_bytes()))
                    }
                    "anima-daemon" if release.stall_file => {
                        let first = futures_util::stream::iter([Ok::<_, std::io::Error>(
                            Bytes::from_static(b"a"),
                        )]);
                        Some(Body::from_stream(
                            first.chain(futures_util::stream::pending()),
                        ))
                    }
                    "anima-daemon" => Some(Body::from(release.file.clone())),
                    _ => None,
                });
                body.ok_or(StatusCode::NOT_FOUND)
            }
        };
        let router = Router::new().route("/{target}/{version}/{name}", get(route));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        Self { origin, asked }
    }

    pub(super) fn origin(&self) -> String {
        self.origin.clone()
    }

    /// The file names that the host was asked for, in order.
    pub(super) fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}
