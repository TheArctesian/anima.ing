//! `anima-hub release record`: the signed release record of a folder (ROL-003 to ROL-005, ROL-010).
//! Only the release job that holds the updater key runs it (R-173).
//! `anima-hub release check-record`: the check of a machine (ROL-010) on a folder, with the public key only.

use std::{collections::BTreeMap, io::Read as _, path::Path};

use release_record::{
    Database, Expected, FORMAT, File, FileCheck, MAX_RECORD_BYTES, Program, RECORD_FILE, Record,
    Refusal, SIGNATURE_FILE,
};
use updater_signature::PublicKey;

use super::command::{PUBLIC_KEY, ReleaseError, files_of, open_key, setting};
use crate::fleet::builds::{Version, model::Target};

/// The largest signature file that is read; a minisign signature in base64 is under 500 bytes.
const MAX_SIGNATURE_BYTES: usize = 4 * 1024;

/// The release commit, 40 hexadecimal digits.
const COMMIT: &str = "ANIMA_RELEASE_COMMIT";
/// The lowest version that the release can replace (ROL-041).
const REPLACES_FROM: &str = "ANIMA_RELEASE_REPLACES_FROM";

/// Names a file or a rule, never a key.
#[derive(Debug, thiserror::Error)]
pub enum RecordError {
    #[error("{0} in the folder is not the file of a program of Anima")]
    NotAProgram(String),
    #[error("the folder holds no program file")]
    Empty,
    #[error("a release record is only for linux-x86_64 and darwin-universal")]
    NoRecordTarget,
    #[error("the release record breaks a rule, or its signature did not check")]
    Refused(#[from] release_record::SignError),
    #[error("{0}")]
    Check(#[from] Refusal),
    #[error("{0} is named by the release record and is not in the folder")]
    Missing(String),
}

/// `None` for a target with no daemon release (OD-ROL-8).
const fn target_of(target: Target) -> Option<release_record::Target> {
    match target {
        Target::LinuxX86_64 => Some(release_record::Target::LinuxX8664),
        Target::DarwinUniversal => Some(release_record::Target::DarwinUniversal),
        Target::WindowsX86_64 => None,
    }
}

fn version_of(text: &str, name: &'static str) -> Result<release_record::Version, ReleaseError> {
    text.parse().map_err(|_| ReleaseError::Setting(name))
}

pub(super) fn record(
    env: &BTreeMap<String, String>,
    target: Target,
    version: Version,
    folder: &Path,
) -> Result<String, ReleaseError> {
    let record_target = target_of(target).ok_or(RecordError::NoRecordTarget)?;
    let commit = setting(env, COMMIT)?.to_owned();
    let replaces_from = version_of(setting(env, REPLACES_FROM)?, REPLACES_FROM)?;
    let mut files = Vec::new();
    for file in files_of(folder)? {
        let program = Program::named(&file.name).ok_or(RecordError::NotAProgram(file.name))?;
        files.push(File::of(program, &file.bytes));
    }
    if files.is_empty() {
        return Err(RecordError::Empty.into());
    }
    files.sort_by_key(|file| file.program.name());
    let record = Record {
        format: FORMAT,
        version: version_of(&version.to_string(), "the version")?,
        commit,
        target: record_target,
        replaces_from,
        database: Database::Compatible,
        files,
    };
    let (key, signed_at) = open_key(env)?;
    let (bytes, signature) = key
        .sign_record(&record, signed_at)
        .map_err(RecordError::from)?;
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(folder.join(name), bytes).map_err(|error| ReleaseError::Folder(error.kind()))
    };
    write(RECORD_FILE, &bytes)?;
    write(SIGNATURE_FILE, signature.as_bytes())?;
    let programs: Vec<&str> = record.files.iter().map(|file| file.name.as_str()).collect();
    Ok(format!(
        "Recorded: {target} {version} with {}. {RECORD_FILE} and its signature are written.",
        programs.join(", ")
    ))
}

/// At most `limit` bytes of `path`, and one more when the file is longer, so that the check refuses it.
fn read_at_most(path: &Path, limit: usize) -> Result<Vec<u8>, ReleaseError> {
    let fault = |error: std::io::Error| ReleaseError::Folder(error.kind());
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(fault)?
        .take(u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(fault)?;
    Ok(bytes)
}

/// The program that the record of `folder` must name: the daemon, or the applications program for
/// a folder of the programs that host applications.
fn expected_program(folder: &Path) -> Program {
    let daemon = !folder.join(Program::Applications.name()).exists();
    if daemon {
        Program::Daemon
    } else {
        Program::Applications
    }
}

/// The size and the SHA-256 of one file of the folder, as its bytes arrive (ROL-010).
fn check_file(folder: &Path, file: &File) -> Result<(), ReleaseError> {
    let mut reader = std::fs::File::open(folder.join(&file.name))
        .map_err(|_| RecordError::Missing(file.name.clone()))?;
    let mut check = FileCheck::new(file);
    let mut chunk = vec![0; 64 * 1024];
    loop {
        let read = reader
            .read(&mut chunk)
            .map_err(|error| ReleaseError::Folder(error.kind()))?;
        if read == 0 {
            break;
        }
        check.update(&chunk[..read]).map_err(RecordError::from)?;
    }
    check.finish().map_err(RecordError::from)?;
    Ok(())
}

/// The check that a machine makes (ROL-010), on the record, its signature and each file that it
/// names in `folder`: the signature with the public key, for this version and target, then the
/// size and the SHA-256 of each file. It needs no secret.
pub(super) fn check_record(
    env: &BTreeMap<String, String>,
    target: Target,
    version: Version,
    folder: &Path,
) -> Result<String, ReleaseError> {
    let record_target = target_of(target).ok_or(RecordError::NoRecordTarget)?;
    let public = PublicKey::from_key_file(setting(env, PUBLIC_KEY)?)
        .map_err(|_| ReleaseError::Setting(PUBLIC_KEY))?;
    let bytes = read_at_most(&folder.join(RECORD_FILE), MAX_RECORD_BYTES)?;
    let signature = read_at_most(&folder.join(SIGNATURE_FILE), MAX_SIGNATURE_BYTES)?;
    let signature = String::from_utf8(signature)
        .ok()
        .filter(|text| text.len() <= MAX_SIGNATURE_BYTES)
        .ok_or(RecordError::Check(Refusal::RecordSignature))?;
    let expected = Expected {
        version: version_of(&version.to_string(), "the version")?,
        target: record_target,
        program: expected_program(folder),
    };
    let checked =
        release_record::check(&bytes, &signature, &public, expected).map_err(RecordError::from)?;
    for file in &checked.record.files {
        check_file(folder, file)?;
    }
    let programs: Vec<&str> = checked
        .record
        .files
        .iter()
        .map(|file| file.name.as_str())
        .collect();
    Ok(format!(
        "Checked: the release record of {target} {version} and {}, with the public key. Nothing is published.",
        programs.join(", ")
    ))
}
