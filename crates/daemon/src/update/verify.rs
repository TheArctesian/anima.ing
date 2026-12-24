//! The check of ROL-010 by the machine itself, in its order: the signature of the record with a
//! public key that this program holds, then the version, the target and the program in the record,
//! then the size and the SHA-256 of the file as its bytes are copied, then the version rules
//! (ROL-012, ROL-041). It uses `crates/release-record`, the same code as the hub (ROL-007) and the
//! release job. Pure but for the reader and the writer that the caller gives.

use std::io::{self, Read, Write};

use release_record::{Admitted, Checked, Expected, File, FileCheck, Program, Refusal, Target};
use updater_signature::PublicKey;

use super::ledger::Installed;
use super::request::Request;

/// The updater public key of the stable Anima releases, the `plugins.updater.pubkey` of the
/// desktop application (`apps/desktop/src-tauri/tauri.conf.json`; a test holds the two equal). The
/// keys are in the program, not in a configuration, so a change of a file of the machine cannot
/// change them (ROL-007, ROL-010).
pub const STABLE_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDU5NDNEQUVBNzA4NEU2NzcKUldSMzVvUnc2dHBEV1FrdklIYktINWhRZ0V6T1RYZ0svQzRpM0dOSGxQN2hwRklOUGRJY3ZpTG4K";

/// The updater public key of the nightly releases, the repository variable
/// `NIGHTLY_UPDATER_PUBLIC_KEY` (the nightly workflow refuses a daemon whose constant is not the
/// variable). Each daemon holds both keys and takes a record that either signed; the hub chooses
/// the channel, and the version rules still hold (R-900, ROL-012).
pub const NIGHTLY_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDIxODhCMEI2ODg5MENBNDgKUldSSXlwQ0l0ckNJSVNNejJqTWJEV0VZRkpvd0JTVXMxaTg1L2hiZTBJV1FqNFF5ZTU1NjE5eTkK";

// The feature `test-release-key` adds the public half of a key made for one acceptance run on a
// disposable machine (R-900). It is off by default; a release build refuses it here, and
// `deploy/bin/daemon-build` refuses a program that holds its mark.
#[cfg(all(feature = "test-release-key", not(debug_assertions)))]
compile_error!(
    "the feature test-release-key is for disposable test machines, never for a release build"
);

/// The public key of a test run, given at the build in `ANIMA_DAEMON_TEST_RELEASE_KEY`.
#[cfg(feature = "test-release-key")]
const TEST_KEY: &str = env!("ANIMA_DAEMON_TEST_RELEASE_KEY");

/// The mark that `deploy/bin/daemon-build` looks for: a program that holds it holds a test key.
#[cfg(feature = "test-release-key")]
#[used]
static TEST_KEY_MARK: [u8; 29] = *b"anima-daemon-test-release-key";

/// The keys that this program trusts for a release record.
#[derive(Clone, Debug)]
pub struct ReleaseKeys(Vec<PublicKey>);

impl ReleaseKeys {
    /// The keys built into this program; `None` if one does not read, which a test refuses.
    #[must_use]
    pub fn built_in() -> Option<Self> {
        #[cfg(not(feature = "test-release-key"))]
        let texts = [STABLE_KEY, NIGHTLY_KEY];
        // The code that takes the test key refers to its mark, so the linker keeps the mark in each
        // program that holds the key: `#[used]` alone does not hold against `--gc-sections`
        // (U11 final pass, D9).
        #[cfg(feature = "test-release-key")]
        let texts = {
            std::hint::black_box(&TEST_KEY_MARK);
            [STABLE_KEY, NIGHTLY_KEY, TEST_KEY]
        };
        texts
            .iter()
            .map(|text| PublicKey::from_key_file(text).ok())
            .collect::<Option<Vec<_>>>()
            .map(Self)
    }

    /// Exactly `keys`, for a test.
    #[must_use]
    pub fn new(keys: Vec<PublicKey>) -> Self {
        Self(keys)
    }

    /// The record checked with the first key whose signature is good.
    ///
    /// # Errors
    ///
    /// `RecordSignature` when no key signed it; else the refusal of the check of the record.
    pub fn check(
        &self,
        record: &[u8],
        signature: &str,
        expected: Expected,
    ) -> Result<Checked, Refusal> {
        self.check_signed(record, signature, expected)
            .map(|(checked, _)| checked)
    }

    /// [`ReleaseKeys::check`], and the key whose signature is good: the bootstrap of a legacy
    /// daemon (U28) keeps the channel of its own program by it.
    ///
    /// # Errors
    ///
    /// The errors of [`ReleaseKeys::check`].
    pub fn check_signed(
        &self,
        record: &[u8],
        signature: &str,
        expected: Expected,
    ) -> Result<(Checked, PublicKey), Refusal> {
        for key in &self.0 {
            match release_record::check(record, signature, key, expected) {
                Err(Refusal::RecordSignature) => {}
                decided => return decided.map(|checked| (checked, *key)),
            }
        }
        Err(Refusal::RecordSignature)
    }
}

/// Whether `key` is the key of the nightly releases ([`NIGHTLY_KEY`]).
#[must_use]
pub fn is_nightly(key: &PublicKey) -> bool {
    PublicKey::from_key_file(NIGHTLY_KEY).is_ok_and(|nightly| nightly == *key)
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
    keys: &ReleaseKeys,
    (request, target): (Request, Target),
    installed: Installed,
) -> Result<(Checked, Admitted), Refusal> {
    let expected = Expected {
        version: request.version,
        target,
        program: Program::Daemon,
    };
    let checked = keys.check(stored.record, stored.signature, expected)?;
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
