//! INS-002, INS-003, OD-17, S12 2.2 step 2, HMD-052, R-206.

use std::path::{Path, PathBuf};

use super::{staged_as, triples};
use crate::builder::{
    artifact,
    job::{Commit, Target, Version},
    plan::{Command, Program, command},
};

pub const PROGRAMS: [(&str, &str); 6] = [
    ("anima-cli", "anima"),
    ("anima-local-hub", "anima-local-hub"),
    ("anima-hub", "anima-hub"),
    ("anima-database", "anima-database"),
    ("anima-gateway", "anima-gateway"),
    ("anima-daemon", "anima-daemon"),
];
/// The programs of Manage applications run on Linux and on a Mac, not on Windows (H33, HOST-028,
/// R-799).
pub const MANAGE_APPLICATIONS: [(&str, &str); 2] = [
    ("anima-applications", "anima-applications"),
    ("anima-applications", "anima-hosting-settings"),
];
/// The variable `crates/anima-cli/build.rs` reads the release version from.
const VERSION_VARIABLE: &str = "ANIMA_VERSION";
/// The variable `crates/daemon/build.rs` reads the source commit from (ROL-051, R-897).
const COMMIT_VARIABLE: &str = "ANIMA_COMMIT";

/// Linux builds for the host, as `tauri build` does there, so its output has no target folder.
fn built(clone: &Path, target: Target, triple: &str, binary: &str) -> PathBuf {
    match target {
        Target::LinuxX86_64 => artifact::target_folder(clone).join(format!("release/{binary}")),
        Target::WindowsX86_64 => {
            artifact::target_folder(clone).join(format!("{triple}/release/{binary}.exe"))
        }
        Target::DarwinUniversal => {
            artifact::target_folder(clone).join(format!("{triple}/release/{binary}"))
        }
    }
}

/// The `(package, binary)` pairs that a bundle for `target` carries.
pub fn of(target: Target) -> impl Iterator<Item = (&'static str, &'static str)> {
    let applications: &[(&str, &str)] = if target == Target::WindowsX86_64 {
        &[]
    } else {
        &MANAGE_APPLICATIONS
    };
    PROGRAMS.into_iter().chain(applications.iter().copied())
}

/// One `cargo build` for every triple of `target` (OD-17).
pub fn build(clone: &Path, target: Target, version: &Version, commit: &Commit) -> Command {
    let mut args = vec!["build", "--release", "--locked"];
    for (package, binary) in of(target) {
        args.extend(["--package", package, "--bin", binary]);
    }
    if target != Target::LinuxX86_64 {
        for triple in triples(target) {
            args.extend(["--target", triple]);
        }
    }
    let mut cargo = command(Program::Cargo, clone, &args);
    cargo
        .env
        .push((VERSION_VARIABLE, version.as_str().to_owned()));
    cargo
        .env
        .push((COMMIT_VARIABLE, commit.as_str().to_owned()));
    if target == Target::WindowsX86_64 {
        cargo
            .env
            .push(("RUSTFLAGS", "-C target-feature=+crt-static".to_owned()));
    }
    cargo
}

pub fn copies(clone: &Path, target: Target) -> Vec<(PathBuf, PathBuf)> {
    of(target)
        .flat_map(|(_, binary)| {
            triples(target).iter().map(move |triple| {
                (
                    built(clone, target, triple, binary),
                    staged_as(clone, binary, triple),
                )
            })
        })
        .collect()
}
