//! Where the daemon keeps the key of this device (K10 Section 15.3, R-NEW-w7key a): a key of the
//! TPM when the machine has one it may use (Linux), else a PKCS#8 file in the daemon's folder,
//! mode 0600, written as the token is. The private part never goes to the hub, to a log or to a
//! command line (LOG-007).
//!
//! Two slots: the key in use, and the next key that a renewal of the token carries (K10 Section
//! 15.7). The next key is stored before the renewal is sent, so a lost answer costs nothing: the
//! daemon sends the same next key again. [`KeyStore::promote`] makes it the key in use when the
//! new token is saved.
//!
//! macOS and Windows keep a key of kind `file` here for now; the Secure Enclave and the TPM
//! provider of Windows are HT-NEW-w7mac and HT-NEW-w7windows.

use std::path::PathBuf;

use daemon_core::device_key::{FileKey, PublicKey, Signature};
use daemon_core::wire::{KeyKind, KeyState};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::home::{Home, HomeError};
use crate::config::private_file::{self, PrivateFileError};

mod signing;
#[cfg(test)]
mod tests;

pub use signing::{CLOCK, Clock, SIGNER, Signer, Signing, sign_request};

const FILE: &str = "device-key";
const TPM: &str = "device-key.tpm";
const NEXT: &str = ".next";
const RECORD: &str = "device-key.json";
/// A PKCS#8 P-256 document is 138 bytes and a wrapped TPM key under 400.
const KEY_LIMIT: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum KeyError {
    #[error("the device key file: {0}")]
    File(#[from] PrivateFileError),
    #[error("the daemon's folder: {0}")]
    Folder(#[from] HomeError),
    #[error("the stored device key does not read")]
    Corrupt,
    #[error("the system gives no random bytes for a device key")]
    Random,
    #[cfg(target_os = "linux")]
    #[error("the TPM: {0}")]
    Tpm(#[from] daemon_core::tpm::TpmError),
}

/// A slot of the store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Current,
    Next,
}

/// The key of this device, ready to sign.
pub enum DeviceKey {
    File(Box<FileKey>),
    #[cfg(target_os = "linux")]
    Tpm(Box<daemon_core::tpm::Wrapped>),
}

impl DeviceKey {
    #[must_use]
    pub const fn kind(&self) -> KeyKind {
        match self {
            Self::File(_) => KeyKind::File,
            #[cfg(target_os = "linux")]
            Self::Tpm(_) => KeyKind::Hardware,
        }
    }

    /// The public part.
    ///
    /// # Panics
    /// Never: [`KeyStore::load`] refuses a TPM key with no public point, and [`KeyStore::make`]
    /// keeps only one whose public point reads.
    #[must_use]
    pub fn public(&self) -> PublicKey {
        match self {
            Self::File(key) => key.public(),
            #[cfg(target_os = "linux")]
            Self::Tpm(key) => key
                .public_key()
                .expect("a kept TPM key has its public part"),
        }
    }

    /// # Errors
    /// [`KeyError`] when the random source fails, or the TPM cannot sign (cleared, or another
    /// computer).
    pub fn sign(&self, message: &[u8]) -> Result<Signature, KeyError> {
        match self {
            Self::File(key) => key.sign(message).ok_or(KeyError::Random),
            #[cfg(target_os = "linux")]
            Self::Tpm(key) => {
                let device =
                    daemon_core::tpm::Device::open(std::path::Path::new(daemon_core::tpm::DEVICE))
                        .map_err(daemon_core::tpm::TpmError::Io)?;
                Ok(daemon_core::tpm::Tpm::new(device).sign(key, message)?)
            }
        }
    }

    /// The `key` member of a K8 body: the public part and its proof.
    ///
    /// # Errors
    /// As [`Self::sign`].
    pub fn offer(
        &self,
        proof: &daemon_core::device_key::Proof<'_>,
    ) -> Result<daemon_core::wire::KeyOffer, KeyError> {
        Ok(daemon_core::wire::KeyOffer {
            algorithm: daemon_core::wire::KeyAlgorithm::Es256,
            public: self.public(),
            kind: self.kind(),
            proof: self.sign(&proof.text())?,
        })
    }
}

/// What the daemon knows of its key at the hub: the identity of the hub, and the state the hub
/// last gave. Not secret: a change of it only makes the signatures fail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyRecord {
    #[serde(default)]
    pub hub: Option<Uuid>,
    #[serde(default)]
    pub state: Option<KeyState>,
}

#[derive(Clone)]
pub struct KeyStore {
    home: Home,
}

impl KeyStore {
    #[must_use]
    pub fn open(home: &Home) -> Self {
        Self { home: home.clone() }
    }

    fn path(&self, name: &str, slot: Slot) -> (PathBuf, String) {
        let name = match slot {
            Slot::Current => name.to_owned(),
            Slot::Next => format!("{name}{NEXT}"),
        };
        (self.home.dir().join(&name), name)
    }

    /// The key of `slot`, `None` when the daemon has none there.
    ///
    /// # Errors
    /// [`KeyError`] when the file cannot be read, is exposed, or does not read.
    pub fn load(&self, slot: Slot) -> Result<Option<DeviceKey>, KeyError> {
        self.home.ensure()?;
        #[cfg(target_os = "linux")]
        if let Some(bytes) = private_file::read_within(&self.path(TPM, slot).0, KEY_LIMIT)? {
            let key = daemon_core::tpm::Wrapped::from_bytes(&bytes)
                .filter(|key| key.public_key().is_some())
                .ok_or(KeyError::Corrupt)?;
            return Ok(Some(DeviceKey::Tpm(Box::new(key))));
        }
        let Some(bytes) = private_file::read_within(&self.path(FILE, slot).0, KEY_LIMIT)? else {
            return Ok(None);
        };
        FileKey::from_pkcs8(&bytes)
            .map(|key| Some(DeviceKey::File(Box::new(key))))
            .ok_or(KeyError::Corrupt)
    }

    /// Makes a new key in `slot`, in the TPM when the machine lets the daemon use one, and
    /// replaces the key that was there.
    ///
    /// # Errors
    /// [`KeyError`] when no key can be made or stored.
    pub fn make(&self, slot: Slot) -> Result<DeviceKey, KeyError> {
        self.home.ensure()?;
        #[cfg(target_os = "linux")]
        if let Some(key) = hardware() {
            private_file::write(self.home.dir(), &self.path(TPM, slot).1, &key.to_bytes())?;
            self.remove(FILE, slot)?;
            return Ok(DeviceKey::Tpm(Box::new(key)));
        }
        let key = FileKey::generate().ok_or(KeyError::Random)?;
        private_file::write(self.home.dir(), &self.path(FILE, slot).1, key.pkcs8())?;
        self.remove(TPM, slot)?;
        Ok(DeviceKey::File(Box::new(key)))
    }

    /// The next key becomes the key in use; nothing happens when there is no next key.
    ///
    /// # Errors
    /// [`KeyError`] when a file cannot be renamed or removed.
    pub fn promote(&self) -> Result<(), KeyError> {
        for (name, other) in [(FILE, TPM), (TPM, FILE)] {
            let (next, _) = self.path(name, Slot::Next);
            if next.exists() {
                std::fs::rename(&next, self.path(name, Slot::Current).0)
                    .map_err(PrivateFileError::Io)?;
                self.remove(other, Slot::Current)?;
                return Ok(());
            }
        }
        Ok(())
    }

    /// Removes each key and the record; a store that holds none is not an error.
    ///
    /// # Errors
    /// [`KeyError`] when a file cannot be removed.
    pub fn forget(&self) -> Result<(), KeyError> {
        for slot in [Slot::Current, Slot::Next] {
            self.remove(FILE, slot)?;
            self.remove(TPM, slot)?;
        }
        remove(&self.home.dir().join(RECORD))
    }

    /// # Errors
    /// [`KeyError`] when the record cannot be read or does not read.
    pub fn record(&self) -> Result<KeyRecord, KeyError> {
        let Some(bytes) = private_file::read_within(&self.home.dir().join(RECORD), KEY_LIMIT)?
        else {
            return Ok(KeyRecord::default());
        };
        serde_json::from_slice(&bytes).map_err(|_| KeyError::Corrupt)
    }

    /// # Errors
    /// [`KeyError`] when the record cannot be written.
    ///
    /// # Panics
    /// Never: a record is plain JSON.
    pub fn save_record(&self, record: KeyRecord) -> Result<(), KeyError> {
        self.home.ensure()?;
        let bytes = serde_json::to_vec(&record).expect("a key record serialises");
        Ok(private_file::write(self.home.dir(), RECORD, &bytes)?)
    }

    /// The key in use, ready to sign for `device`; `None` when the daemon has no key or does not
    /// know the identity of its hub.
    ///
    /// # Errors
    /// As [`Self::load`] and [`Self::record`].
    pub fn signing(&self, device: Uuid) -> Result<Option<Signing>, KeyError> {
        let (Some(key), KeyRecord { hub: Some(hub), .. }) =
            (self.load(Slot::Current)?, self.record()?)
        else {
            return Ok(None);
        };
        Ok(Some(Signing::new(key, hub, device)))
    }

    /// Puts the key in use of the daemon at `home` into the signer of this process; a key that
    /// does not read signs nothing, and the hub then refuses what needs a signature.
    pub fn sign_for(home: &Home, device: Uuid) {
        let signing = Self::open(home).signing(device).unwrap_or_else(|error| {
            tracing::error!(%error, "the device key could not be used");
            None
        });
        SIGNER.set(signing);
    }

    fn remove(&self, name: &str, slot: Slot) -> Result<(), KeyError> {
        remove(&self.path(name, slot).0)
    }
}

fn remove(path: &std::path::Path) -> Result<(), KeyError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(PrivateFileError::Io(error).into()),
    }
}

/// A new key of the TPM, or `None` when the machine has no TPM the daemon may open, or the TPM
/// refuses (an owner hierarchy with an authorization value): the daemon then uses a file.
#[cfg(target_os = "linux")]
fn hardware() -> Option<daemon_core::tpm::Wrapped> {
    let device =
        daemon_core::tpm::Device::open(std::path::Path::new(daemon_core::tpm::DEVICE)).ok()?;
    match daemon_core::tpm::Tpm::new(device).create_key() {
        Ok(key) => Some(key).filter(|key| key.public_key().is_some()),
        Err(error) => {
            tracing::warn!(%error, "the TPM made no device key; the daemon keeps it in a file");
            None
        }
    }
}
