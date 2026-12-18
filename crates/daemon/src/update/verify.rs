//! The check of ROL-010 by the machine itself, in its order: the signature of the record with the
//! public key that this program holds, then the version, the target and the program in the record,
//! then the size and the SHA-256 of the file as its bytes are copied, then the version rules
//! (ROL-012, ROL-041). It uses `crates/release-record`, the same code as the hub (ROL-007) and the
//! release job. Pure but for the reader and the writer that the caller gives.

use std::io::{self, Read, Write};

use release_record::{Admitted, Checked, Expected, File, FileCheck, Program, Refusal, Target};
use updater_signature::PublicKey;

use super::ledger::Installed;
use super::request::Request;

/// The updater public key of the Anima releases, the `plugins.updater.pubkey` of the desktop
/// application (`apps/desktop/src-tauri/tauri.conf.json`; a test holds the two equal). It is in the
/// program, not in a configuration, so a change of a file of the machine cannot change it
/// (ROL-007, ROL-010).
pub const RELEASE_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDU5NDNEQUVBNzA4NEU2NzcKUldSMzVvUnc2dHBEV1FrdklIYktINWhRZ0V6T1RYZ0svQzRpM0dOSGxQN2hwRklOUGRJY3ZpTG4K";

/// The key of [`RELEASE_KEY`]; `None` only if the constant breaks, which a test refuses.
#[must_use]
pub fn release_key() -> Option<PublicKey> {
    PublicKey::from_key_file(RELEASE_KEY).ok()
}

/// What the daemon stored: the record and the text of its signature file.
#[derive(Clone, Copy, Debug)]
pub struct Stored<'a> {
    pub record: &'a [u8],
    pub signature: &'a str,
}

/// The record of the requested version, checked, and why the machine takes it.
///
/// # Errors
///
/// The [`Refusal`] of the first check that fails, in the order of ROL-010.
pub fn admit(
    stored: Stored<'_>,
    key: &PublicKey,
    (request, target): (Request, Target),
    installed: Installed,
) -> Result<(Checked, Admitted), Refusal> {
    let expected = Expected {
        version: request.version,
        target,
        program: Program::Daemon,
    };
    let checked = release_record::check(stored.record, stored.signature, key, expected)?;
    let admitted = release_record::admits(&checked.record, installed.version, installed.previous)?;
    Ok((checked, admitted))
}

/// Why a copy of the file stopped.
#[derive(Debug, thiserror::Error)]
pub enum CopyError {
    #[error(transparent)]
    Refused(#[from] Refusal),
    #[error("the file could not be copied: {0}")]
    Io(io::ErrorKind),
}

/// Copies the file of the daemon from `from` to `to` and checks it as its bytes go, reading at
/// most one byte more than the record gives. The copy is what is installed, so a later change of
/// the daemon's file has no effect (no TOCTOU).
///
/// # Errors
///
/// `FileMismatch` for a size or a SHA-256 that is not that of the record; `Io` when a read or a
/// write fails.
pub fn copy_checked(from: impl Read, to: &mut impl Write, file: &File) -> Result<(), CopyError> {
    let mut check = FileCheck::new(file);
    let mut from = from.take(file.size.saturating_add(1));
    let mut chunk = vec![0; 64 * 1024];
    loop {
        let read = from
            .read(&mut chunk)
            .map_err(|error| CopyError::Io(error.kind()))?;
        if read == 0 {
            break;
        }
        check.update(&chunk[..read])?;
        to.write_all(&chunk[..read])
            .map_err(|error| CopyError::Io(error.kind()))?;
    }
    check.finish()?;
    Ok(())
}
