//! Where the daemon keeps its token (MET-013, K8 Section 2): the `Renewed` body with the hub
//! origin added, so the expiry and the hub are stored with the token.

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{DaemonToken, Renewed};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::config::home::Home;
use crate::config::origin::Origin;
use crate::keychain_wait;

#[cfg(not(target_os = "macos"))]
mod file;
#[cfg(target_os = "macos")]
mod holder_authority;
#[cfg(target_os = "macos")]
mod keychain;

#[cfg(not(target_os = "macos"))]
use file::Backend;
#[cfg(target_os = "macos")]
use keychain::Backend;

/// The latest expiry the daemon keeps: a token lives 365 days (MET-013), so a later date from
/// the hub is capped here and the daemon renews on its own schedule.
pub const MAX_LIFE: TimeDelta = TimeDelta::days(366);

pub struct Credential {
    pub token: DaemonToken,
    pub expires_at: DateTime<Utc>,
    /// The hub origin kept beside the token: the daemon refuses to send the token to another
    /// (on macOS the Keychain record is the one place an attacker with file access cannot edit).
    pub hub: Origin,
}

#[derive(Deserialize)]
struct HubField {
    hub: String,
}

#[derive(Serialize)]
struct Record<'a> {
    #[serde(flatten)]
    renewed: Renewed,
    hub: &'a str,
}

/// Bytes a record needs besides the hub's text: the token, its key, the expiry and the
/// punctuation come to under 150; the hub's text may grow to 6 bytes a character when escaped.
fn record_room(hub: &str) -> usize {
    256 + 6 * hub.len()
}

#[derive(Debug, thiserror::Error)]
pub enum TokenStoreError {
    #[error("the token file: {0}")]
    File(#[from] crate::config::private_file::PrivateFileError),
    #[error("the stored token record does not read")]
    Corrupt,
    /// The record reads, but it was made for a different folder of the daemon.
    #[cfg(target_os = "macos")]
    #[error(
        "the stored token belongs to a different folder of the daemon: make a new code on the device's page and enrol again"
    )]
    OtherHome,
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    #[error("the protected Linux token store is unavailable")]
    LinuxAuthority,
    #[error("the daemon's folder: {0}")]
    Folder(#[from] crate::config::home::HomeError),
    #[cfg(target_os = "macos")]
    #[error("the Keychain: {0}")]
    Keychain(String),
    /// macOS asks the person to allow this program the token, and nobody answered in time
    /// (R-322).
    #[error(
        "this computer's daemon needs you to allow it in the Keychain: click Always Allow in the window of macOS"
    )]
    KeychainWaits,
}

#[derive(Clone)]
pub struct TokenStore {
    backend: Backend,
    /// How long a call of the Keychain waits for the person at most (R-322); the file store
    /// never waits.
    deadline: Duration,
}

impl Credential {
    #[must_use]
    pub fn received(
        token: DaemonToken,
        expires_at: DateTime<Utc>,
        hub: Origin,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            token,
            expires_at: expires_at.min(now + MAX_LIFE),
            hub,
        }
    }

    /// The error says only that the record does not read: the parser's message could quote the
    /// token (LOG-007).
    ///
    /// # Errors
    /// [`TokenStoreError::Corrupt`] for a record that does not read.
    pub fn from_record(bytes: &[u8]) -> Result<Self, TokenStoreError> {
        let record: Renewed =
            serde_json::from_slice(bytes).map_err(|_| TokenStoreError::Corrupt)?;
        let field: HubField =
            serde_json::from_slice(bytes).map_err(|_| TokenStoreError::Corrupt)?;
        let hub = Origin::parse_kept(&field.hub).map_err(|_| TokenStoreError::Corrupt)?;
        Ok(Self {
            token: record.token,
            expires_at: record.expires_at,
            hub,
        })
    }

    /// The buffer has room for the record from the start, so it never moves and its wipe on
    /// drop covers the token.
    pub(crate) fn render(self) -> Zeroizing<Vec<u8>> {
        let hub = self.hub.as_text();
        let record = Record {
            renewed: Renewed {
                token: self.token,
                expires_at: self.expires_at,
            },
            hub: &hub,
        };
        let mut bytes = Zeroizing::new(Vec::with_capacity(record_room(&hub)));
        serde_json::to_writer(&mut *bytes, &record).expect("a token record serialises");
        bytes
    }
}

impl TokenStore {
    #[must_use]
    pub fn open(home: &Home) -> Self {
        Self {
            backend: Backend::open(home),
            deadline: keychain_wait::DEADLINE,
        }
    }

    /// A longer Keychain wait, for a person at the terminal who needs time to answer the window
    /// of macOS.
    #[must_use]
    pub fn waiting(&self, deadline: Duration) -> Self {
        Self {
            backend: self.backend.clone(),
            deadline,
        }
    }

    /// # Errors
    /// [`TokenStoreError`] when the store cannot be read, is exposed, or does not parse.
    pub fn load(&self) -> Result<Option<Credential>, TokenStoreError> {
        let Some(bytes) = self.backend.read(self.deadline)? else {
            return Ok(None);
        };
        Credential::from_record(&bytes).map(Some)
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn holder_authority(
        &self,
        config: Option<&crate::config::Config>,
    ) -> Result<Option<Zeroizing<[u8; 32]>>, TokenStoreError> {
        let Some(bytes) = self.backend.read(self.deadline)? else {
            return Ok(None);
        };
        if !holder_authority::bound(&bytes).ok_or(TokenStoreError::Corrupt)? {
            return Ok(None);
        }
        let config = config.ok_or(TokenStoreError::Corrupt)?;
        holder_authority::at(&bytes, config, &self.backend.folder()?)
            .map(Some)
            .ok_or(TokenStoreError::Corrupt)
    }

    #[cfg(unix)]
    pub(crate) fn remote_credential(
        &self,
        config: &crate::config::Config,
    ) -> Result<Option<Credential>, TokenStoreError> {
        #[cfg(target_os = "macos")]
        {
            if !keychain::release_daemon()? {
                return Ok(None);
            }
            let Some(bytes) = self.backend.read(self.deadline)? else {
                return Ok(None);
            };
            if holder_authority::at(&bytes, config, &self.backend.folder()?).is_none() {
                return Ok(None);
            }
            Credential::from_record(&bytes).map(Some)
        }
        #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
        {
            if !self.backend.is_protected() {
                return Ok(None);
            }
            let Some((bytes, device, _)) =
                crate::linux_role::credential().map_err(|_| TokenStoreError::LinuxAuthority)?
            else {
                return Ok(None);
            };
            let credential = Credential::from_record(&bytes)?;
            Ok((device == config.device && credential.hub == config.hub).then_some(credential))
        }
        #[cfg(not(any(
            target_os = "macos",
            all(target_os = "linux", target_pointer_width = "64")
        )))]
        {
            let _ = config;
            self.load()
        }
    }

    /// The old credential stays when this fails (K8 Section 5).
    ///
    /// # Errors
    /// [`TokenStoreError`] when it cannot be written.
    pub fn save(&self, credential: &Credential) -> Result<(), TokenStoreError> {
        self.write(credential, None)
    }

    /// The Keychain item is made afresh.
    ///
    /// # Errors
    /// [`TokenStoreError`] when it cannot be written.
    pub fn save_new(
        &self,
        credential: &Credential,
        device: uuid::Uuid,
    ) -> Result<(), TokenStoreError> {
        self.write(credential, Some(device))
    }

    /// A store that holds none is not an error, so a second call ends the same as the first
    /// (HMD-056).
    ///
    /// # Errors
    /// [`TokenStoreError`] when it cannot be deleted.
    pub fn forget(&self) -> Result<(), TokenStoreError> {
        self.backend.delete(self.deadline)
    }

    fn write(
        &self,
        credential: &Credential,
        device: Option<uuid::Uuid>,
    ) -> Result<(), TokenStoreError> {
        let token =
            DaemonToken::parse(credential.token.expose()).ok_or(TokenStoreError::Corrupt)?;
        let copy = Credential {
            token,
            expires_at: credential.expires_at,
            hub: credential.hub.clone(),
        };
        self.backend.write(&copy.render(), device, self.deadline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn met_013_the_record_is_written_into_room_made_at_the_start() {
        let hub = Origin::parse("https://hub.example").expect("origin");
        let credential = Credential {
            token: DaemonToken::from_random([3; 32]),
            expires_at: DateTime::UNIX_EPOCH,
            hub: hub.clone(),
        };
        let room = Vec::<u8>::with_capacity(record_room(&hub.as_text())).capacity();
        let bytes = credential.render();
        assert_eq!(
            bytes.capacity(),
            room,
            "the buffer did not grow, so it did not move"
        );
        assert!(bytes.starts_with(b"{\"token\":"));
        assert!(bytes.ends_with(b"\"hub\":\"https://hub.example\"}"));
    }
}
