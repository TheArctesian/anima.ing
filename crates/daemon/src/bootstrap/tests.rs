//! Tests of the bootstrap (task U28). Keys are made by the reference minisign crate for each run;
//! no real key is read (UPD-012). No test needs root or systemd: a fake machine stands for systemd,
//! and each folder of the layout is below a temporary root.

mod check;
mod fetch;
mod final_review;
mod hardening;
mod journal;
mod keys;
mod legacy;
mod legacy_version;
mod machine;
mod programs;
mod review;
mod run;

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use release_record::{Database, FORMAT, File, Program, Record, Target, Version};
use updater_signature::{PublicKey, SecretKey};

use super::layout::{DAEMON_UNIT, Paths};

pub const VERSION: &str = "0.9.0";
pub const NEW_PROGRAM: &[u8] = b"#!/bin/sh\n# a new daemon, as far as a bootstrap cares\n";

pub fn version(text: &str) -> Version {
    text.parse().unwrap()
}

pub fn key() -> SecretKey {
    key_pair().0
}

/// A throwaway key, and the text of its public half in the form of the updater key.
pub fn key_pair() -> (SecretKey, String) {
    let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let text = STANDARD.encode(pair.sk.to_box(None).unwrap().into_string());
    let public = STANDARD.encode(pair.pk.to_box().unwrap().into_string());
    (
        SecretKey::from_key_file(text.as_bytes(), None).unwrap(),
        public,
    )
}

/// A signed release of `program` in `folder`, with the layout of the release host.
pub fn release(folder: &Path, key: &SecretKey, program: &[u8]) -> PublicKey {
    release_of(folder, key, program, version(VERSION))
}

/// [`release`] of the version `of`.
pub fn release_of(folder: &Path, key: &SecretKey, program: &[u8], of: Version) -> PublicKey {
    std::fs::create_dir_all(folder).unwrap();
    let record = Record {
        format: FORMAT,
        version: of,
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
        target: Target::LinuxX8664,
        replaces_from: version("0.1.0").min(of),
        database: Database::Compatible,
        files: vec![File::of(Program::Daemon, program)],
    };
    let (bytes, signature) = release_record::sign(&record, key, 1_800_000_000).unwrap();
    std::fs::write(folder.join("release-record.json"), bytes).unwrap();
    std::fs::write(folder.join("release-record.json.sig"), signature).unwrap();
    std::fs::write(folder.join("anima-daemon"), program).unwrap();
    key.public_key()
}

/// The legacy daemon unit as `anima-daemon install --system` writes it for `program`, with the
/// folder of `paths`.
pub fn legacy_unit(paths: &Paths, program: &str) -> String {
    let home = format!("Environment=ANIMA_DAEMON_HOME={}\n", paths.home.display());
    crate::units::render::system_unit(Path::new(program))
        .unwrap()
        .replace(super::setup::HOME_LINE, &home)
}

fn private(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// A machine with a legacy system unit for `/usr/local/bin/anima-daemon` and an enrolled home
/// with files in each place the daemon keeps them.
pub fn legacy_machine(root: &Path) -> Paths {
    let paths = Paths::below(root);
    std::fs::create_dir_all(&paths.update.units).unwrap();
    let unit = legacy_unit(&paths, "/usr/local/bin/anima-daemon");
    std::fs::write(paths.unit(DAEMON_UNIT), unit).unwrap();
    std::fs::create_dir_all(paths.home.join("threads/work")).unwrap();
    for (name, text) in [
        ("token", "a token that no test prints"),
        ("daemon.json", "{\"hub\":\"https://hub.example\"}"),
        ("device-key", "an identity"),
        ("buffer.jsonl", "points"),
        ("threads/work/notes.txt", "a workspace"),
    ] {
        let path = paths.home.join(name);
        std::fs::write(&path, text).unwrap();
        private(&path, 0o600);
    }
    private(&paths.home.join("threads/work"), 0o700);
    private(&paths.home.join("threads"), 0o700);
    private(&paths.home, 0o700);
    paths
}

/// The user id of the account that runs the tests.
pub fn me() -> u32 {
    rustix::process::getuid().as_raw()
}
