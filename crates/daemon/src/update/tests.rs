//! The tests of the update: the pure rules, and the second unit on a temporary layout with a
//! machine that a test drives (no systemd, no clock, no network). Keys are made by the reference
//! minisign crate; no real key is read (UPD-012).

mod busy;
mod fetch;
mod final_review;
mod hostile;
mod layout;
mod machine;
mod review;
mod trial;
mod unit;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use release_record::{Database, FORMAT, File, Program, Record, Target, Version};
use sha2::{Digest as _, Sha256};
use updater_signature::SecretKey;

use super::layout::Layout;
use super::ledger::{INSTALLED_FILE, Installed};
use super::request::Request;
use super::unit::{RECORD_FILE, REQUEST_FILE, SIGNATURE_FILE, STAGED_FILE, Unit};
use super::verify::ReleaseKeys;

const TIME: u64 = 1_800_000_000;

fn key() -> SecretKey {
    let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let text = STANDARD.encode(pair.sk.to_box(None).unwrap().into_string());
    SecretKey::from_key_file(text.as_bytes(), None).unwrap()
}

fn version(text: &str) -> Version {
    text.parse().unwrap()
}

/// The bytes of a program of the test machine: what it does at each start, and its version.
fn program(behaviour: &str, version: &str) -> Vec<u8> {
    format!("{behaviour} {version}\n").into_bytes()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").unwrap();
            text
        })
}

fn record(version_text: &str, bytes: &[u8]) -> Record {
    Record {
        format: FORMAT,
        version: version(version_text),
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        target: Target::LinuxX8664,
        replaces_from: version("0.0.0"),
        database: Database::Compatible,
        files: vec![File {
            name: "anima-daemon".to_owned(),
            program: Program::Daemon,
            size: bytes.len() as u64,
            sha256: hex(bytes),
        }],
    }
}

/// A machine with version `installed` in place, its updater and its installed version.
struct Bench {
    _root: tempfile::TempDir,
    layout: Layout,
    key: SecretKey,
}

impl Bench {
    fn new(installed: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let layout = Layout::below(root.path());
        for folder in [
            &layout.programs,
            &layout.inbox,
            &layout.check,
            &layout.own,
            &layout.units,
        ] {
            std::fs::create_dir_all(folder).unwrap();
        }
        std::fs::write(layout.current(), program("good", installed)).unwrap();
        std::fs::hard_link(layout.current(), layout.updater()).unwrap();
        let kept = Installed {
            version: version(installed),
            previous: None,
        };
        std::fs::write(
            layout.own.join(INSTALLED_FILE),
            serde_json::to_vec(&kept).unwrap(),
        )
        .unwrap();
        Self {
            _root: root,
            layout,
            key: key(),
        }
    }

    fn unit(&self) -> Unit {
        Unit {
            layout: self.layout.clone(),
            // The signing key second, as the nightly key is: a record that either key signed passes.
            keys: ReleaseKeys::new(vec![key().public_key(), self.key.public_key()]),
            target: Target::LinuxX8664,
            built: None,
        }
    }

    /// What the daemon stores for `version`, a program that does `behaviour`, signed by the key
    /// of the bench, and the request last.
    fn stage(&self, version_text: &str, behaviour: &str, id: u64) {
        let bytes = program(behaviour, version_text);
        let (record, signature) =
            release_record::sign(&record(version_text, &bytes), &self.key, TIME).unwrap();
        self.put(RECORD_FILE, &record);
        self.put(SIGNATURE_FILE, signature.as_bytes());
        self.put(STAGED_FILE, &bytes);
        self.ask(version_text, false, id);
    }

    fn ask(&self, version_text: &str, again: bool, id: u64) {
        let request = Request {
            version: version(version_text),
            again,
            id,
        };
        self.put(REQUEST_FILE, &request.bytes());
    }

    fn put(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.layout.inbox.join(name), bytes).unwrap();
    }

    fn current(&self) -> String {
        String::from_utf8(std::fs::read(self.layout.current()).unwrap()).unwrap()
    }

    fn own(&self, name: &str) -> Option<serde_json::Value> {
        let bytes = std::fs::read(self.layout.own.join(name)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}
