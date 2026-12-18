//! The read of one daemon release from the release host (ROL-005 to ROL-007): the record, its
//! signature and `anima-daemon` under `<target>/<version>/`. Each byte is hostile until the check:
//! no length that the host gives is trusted, and a body longer than its limit is refused as it
//! arrives. The program file is checked as it is written, and a release that fails a check leaves
//! nothing in the folder (ROL-011).

use std::{io, time::Duration};

use release_record::{
    Database, Expected, FileCheck, MAX_RECORD_BYTES, Program, RECORD_FILE, Refusal, SIGNATURE_FILE,
};
use reqwest::{Client, StatusCode, Url};
use tokio::io::AsyncWriteExt as _;
use updater_signature::PublicKey;

use super::super::model::{Release, Target};
use super::kept::{Kept, MAX_SIGNATURE_BYTES, Shelf, record_target, target_text, write_private};
use crate::fleet::builds::Version;

/// Why a release was not kept. Names a part of the release, never bytes of it.
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("the address of the release host is not an origin")]
    Address,
    #[error("the release host cannot be reached")]
    Unreachable,
    #[error("the release host answered {status} for {part}")]
    Status { status: u16, part: &'static str },
    /// The check of ROL-010 refused the release; the code is that of K8 Section 8.1.
    #[error("the release is refused: {}", .0.code())]
    Refused(#[from] Refusal),
    #[error("the release cannot be kept ({0})")]
    Disk(io::ErrorKind),
    #[error("the release is older than the two releases of its target that the hub keeps")]
    Older,
    /// The whole read took longer than the deadline of the host; nothing of it is kept.
    #[error("the release host did not send the release in time")]
    Late,
}

impl From<io::Error> for FetchError {
    fn from(error: io::Error) -> Self {
        Self::Disk(error.kind())
    }
}

/// The deadline of a read that the hub starts: 256 MiB, the largest file of ROL-010, at a little
/// more than 150 KB/s. A host slower than that is refused and read again at the next turn.
pub const FETCH_DEADLINE: Duration = Duration::from_mins(30);

/// The release host and the client that reads it.
#[derive(Clone, Copy)]
pub struct ReleaseHost<'a> {
    pub http: &'a Client,
    /// An origin, such as `https://releases.anima.ing` (K7 `ANIMA_RELEASES_PUBLIC_BASE`).
    pub origin: &'a str,
    /// The longest time that the read of one whole release may take. The timeout of the client
    /// limits each read; this limits a host that sends a few bytes at a time.
    pub deadline: Duration,
}

/// The release that the hub wants for one target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub version: Version,
    pub target: Target,
}

/// The bytes of one body, refused as soon as they pass `limit`.
#[derive(Debug)]
pub(in crate::fleet::rollout) struct Gathered {
    bytes: Vec<u8>,
    limit: usize,
}

impl Gathered {
    pub(in crate::fleet::rollout) const fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
        }
    }

    /// `false`, and nothing kept, when the body passes the limit with this chunk.
    pub(in crate::fleet::rollout) fn push(&mut self, chunk: &[u8]) -> bool {
        if chunk.len() > self.limit - self.bytes.len() {
            return false;
        }
        self.bytes.extend_from_slice(chunk);
        true
    }

    pub(in crate::fleet::rollout) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

fn address(host: ReleaseHost<'_>, wanted: Wanted, name: &str) -> Result<Url, FetchError> {
    let mut url = Url::parse(host.origin).map_err(|_| FetchError::Address)?;
    if url.cannot_be_a_base()
        || url.query().is_some()
        || url.fragment().is_some()
        || !matches!(url.path(), "" | "/")
    {
        return Err(FetchError::Address);
    }
    url.path_segments_mut()
        .map_err(|()| FetchError::Address)?
        .clear()
        .extend([
            target_text(wanted.target),
            &wanted.version.to_string(),
            name,
        ]);
    Ok(url)
}

async fn answer(
    host: ReleaseHost<'_>,
    url: Url,
    part: &'static str,
) -> Result<reqwest::Response, FetchError> {
    let response = host
        .http
        .get(url)
        .send()
        .await
        .map_err(|_| FetchError::Unreachable)?;
    if response.status() == StatusCode::OK {
        Ok(response)
    } else {
        Err(FetchError::Status {
            status: response.status().as_u16(),
            part,
        })
    }
}

/// The whole body, or `too_long` when it passes `limit`.
async fn body(
    mut response: reqwest::Response,
    limit: usize,
    too_long: Refusal,
) -> Result<Vec<u8>, FetchError> {
    let mut gathered = Gathered::new(limit);
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| FetchError::Unreachable)?
    {
        if !gathered.push(&chunk) {
            return Err(too_long.into());
        }
    }
    Ok(gathered.into_bytes())
}

/// Writes the program file to `path` while it checks it (ROL-010); reads no byte past the size of the record.
async fn program_file(
    mut response: reqwest::Response,
    check: &mut FileCheck,
    path: &std::path::Path,
) -> Result<(), FetchError> {
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(path).await?;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| FetchError::Unreachable)?
    {
        check.update(&chunk)?;
        file.write_all(&chunk).await?;
    }
    file.sync_all().await?;
    Ok(())
}

/// Reads `wanted` from the release host, checks it with `public` (ROL-007, ROL-010) and keeps it
/// in `shelf` (ROL-008). The record and the signature come first; the program file is read only
/// for a record that passed its check.
///
/// # Errors
///
/// The host cannot be reached or did not answer 200, the check refused a part, the folder
/// cannot hold the release, or the read passed the deadline of the host.
pub async fn fetch(
    host: ReleaseHost<'_>,
    wanted: Wanted,
    public: &PublicKey,
    shelf: &Shelf,
) -> Result<Kept, FetchError> {
    // At the deadline the read is dropped: its incoming folder goes with it (ROL-011).
    tokio::time::timeout(host.deadline, read_and_keep(host, wanted, public, shelf))
        .await
        .map_err(|_| FetchError::Late)?
}

async fn read_and_keep(
    host: ReleaseHost<'_>,
    wanted: Wanted,
    public: &PublicKey,
    shelf: &Shelf,
) -> Result<Kept, FetchError> {
    let record = answer(host, address(host, wanted, RECORD_FILE)?, "the record").await?;
    let record = body(record, MAX_RECORD_BYTES, Refusal::RecordMismatch).await?;
    let signature = answer(
        host,
        address(host, wanted, SIGNATURE_FILE)?,
        "the signature",
    )
    .await?;
    let signature = body(signature, MAX_SIGNATURE_BYTES, Refusal::RecordSignature).await?;
    let signature = String::from_utf8(signature).map_err(|_| Refusal::RecordSignature)?;
    let expected = Expected {
        version: wanted.version,
        target: record_target(wanted.target),
        program: Program::Daemon,
    };
    let checked = release_record::check(&record, &signature, public, expected)?;
    let incoming = shelf.incoming()?;
    let file = answer(
        host,
        address(host, wanted, &checked.file.name)?,
        "the daemon file",
    )
    .await?;
    let mut check = FileCheck::new(&checked.file);
    program_file(
        file,
        &mut check,
        &incoming.path().join(Program::Daemon.name()),
    )
    .await?;
    check.finish()?;
    write_private(&incoming.path().join(RECORD_FILE), &record)?;
    write_private(&incoming.path().join(SIGNATURE_FILE), signature.as_bytes())?;
    let release = Release {
        version: wanted.version,
        target: wanted.target,
        replaces_from: checked.record.replaces_from,
    };
    let folder = shelf.keep(incoming, release)?;
    Ok(Kept {
        release,
        restore_needed: checked.record.database == Database::RestoreNeeded,
        record,
        signature,
        file: folder.join(Program::Daemon.name()),
        size: checked.file.size,
    })
}
