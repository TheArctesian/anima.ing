//! TH137. Android emulator leases isolated from the operator's AVD and ADB server.

mod journal;
mod rotation;
mod sdk;
#[cfg(test)]
pub(crate) mod tests;
mod video;

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use tokio::time::Instant;
use uuid::Uuid;

use super::screenshot;
pub use super::screenshot::DeviceScreenshot as EmulatorScreenshot;
pub use rotation::AndroidDisplayRotation;
pub use video::AndroidAvccBatch;

use self::{
    journal::{Entry, Journal, Stage},
    sdk::{EmulatorProcess, Sdk},
};
use super::LeaseKey;
use crate::config::home::Home;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmulatorSpec {
    image: String,
    device_type: String,
}

impl EmulatorSpec {
    /// # Errors
    /// Rejects anything except a fixed installed system-image ID and device-type ID.
    pub fn new(image: String, device_type: String) -> Result<Self, EmulatorError> {
        let spec = Self { image, device_type };
        if !spec.valid() {
            return Err(EmulatorError::Selection);
        }
        Ok(spec)
    }

    fn valid(&self) -> bool {
        let mut parts = self.image.split(';');
        parts.next() == Some("system-images")
            && parts.clone().count() == 3
            && parts.all(identifier)
            && identifier(&self.device_type)
    }
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 96
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmulatorStage {
    Provisioning,
    Booting,
    Reclaiming,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EmulatorError {
    #[error("unknown Android lease")]
    Lease,
    #[error("the Android image or device type is unavailable")]
    Selection,
    #[error("the lease generation or image selection differs")]
    Conflict,
    #[error("the Android lease has ended")]
    Ended,
    #[error("the Android lease journal is unavailable")]
    Storage,
    #[error("the Android lease journal is already held")]
    Busy,
    #[error("the Android SDK tool did not finish successfully")]
    Tool,
    #[error("the Android emulator did not boot")]
    BootFailed,
    #[error("the Android device or process cannot be verified")]
    Ownership,
    #[error("the Android device outcome is unconfirmed")]
    Unconfirmed,
}

#[derive(Debug)]
pub struct EmulatorLeases {
    journal: Journal,
    sdk: Sdk,
    running: BTreeMap<Uuid, EmulatorProcess>,
}

impl EmulatorLeases {
    /// # Errors
    /// Rejects an insecure local state directory or uninstalled toolchain.
    pub fn open(home: &Home, sdk: &Path, java: &Path) -> Result<Self, EmulatorError> {
        let journal = Journal::open(home.dir())?;
        let sdk = Sdk::open(sdk, java)?;
        Ok(Self {
            journal,
            sdk,
            running: BTreeMap::new(),
        })
    }

    /// Whether the locally configured SDK has a supported system image.
    #[must_use]
    pub fn can_prepare(&self) -> bool {
        self.sdk.can_prepare()
    }

    /// Reports SDK identifiers verified in the worker’s private AVD environment.
    ///
    /// # Errors
    /// A missing SDK or failed bounded inventory probe produces no catalogue.
    pub async fn offers(&self) -> Result<daemon_core::wire::AndroidEmulatorOffers, EmulatorError> {
        let scope = self.journal.offer_scope()?;
        self.sdk.offers(&scope).await
    }

    /// Owned lease generations that can be considered for a fresh screen permit.
    pub fn screen_ready(&self) -> impl Iterator<Item = LeaseKey> + '_ {
        self.journal
            .screen_ready()
            .filter(|key| self.running.contains_key(&key.lease))
    }

    /// # Errors
    /// A mismatched generation or unreadable journal cannot identify the owner.
    pub fn owns(&self, lease: LeaseKey) -> Result<bool, EmulatorError> {
        match self.journal.exact(lease) {
            Ok(_) => Ok(true),
            Err(EmulatorError::Lease) => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// # Errors
    /// Rejects invalid and stale leases, unavailable images, and unverified runtime state.
    pub async fn prepare(
        &mut self,
        lease: LeaseKey,
        spec: EmulatorSpec,
        mut progress: impl FnMut(EmulatorStage),
    ) -> Result<(), EmulatorError> {
        let mut entry = match self.journal.find(lease)? {
            Some(entry) if entry.spec == spec => entry,
            Some(_) => return Err(EmulatorError::Conflict),
            None => {
                let entry = Entry::new(lease, spec);
                let scope = self.journal.scope(&entry)?;
                self.sdk.require_installed(&scope, &entry.spec).await?;
                progress(EmulatorStage::Provisioning);
                self.journal.save(lease.lease, &entry)?;
                self.sdk.create(&scope, &entry.spec).await?;
                entry
            }
        };
        let scope = self.journal.scope(&entry)?;
        match entry.stage {
            Stage::Creating => {
                entry.binding = Some(scope.verify_creation(&entry.spec)?);
                entry.stage = Stage::Created;
                self.journal.save(lease.lease, &entry)?;
            }
            Stage::Created => scope.verify_bound(entry.binding.ok_or(EmulatorError::Ownership)?)?,
            Stage::Ready { .. } => {
                scope.verify_bound(entry.binding.ok_or(EmulatorError::Ownership)?)?;
                let process = self
                    .running
                    .get_mut(&lease.lease)
                    .ok_or(EmulatorError::Unconfirmed)?;
                return self.sdk.confirm_ready(&scope, process).await;
            }
            Stage::Launching { .. } => return Err(EmulatorError::Unconfirmed),
            Stage::Clean { boot_failed: true } => return Err(EmulatorError::BootFailed),
            Stage::Reclaiming { .. } | Stage::Clean { .. } => return Err(EmulatorError::Ended),
        }
        progress(EmulatorStage::Booting);
        self.boot(lease, entry).await
    }

    async fn boot(&mut self, lease: LeaseKey, mut entry: Entry) -> Result<(), EmulatorError> {
        let scope = self.journal.scope(&entry)?;
        for attempt in entry.boots..2 {
            let reservation = sdk::Ports::allocate()?;
            let ports = reservation.ports();
            entry.boots = attempt + 1;
            entry.stage = Stage::Launching { ports };
            self.journal.save(lease.lease, &entry)?;
            match self.sdk.launch(&scope, reservation).await {
                Ok(running) => {
                    self.running.insert(lease.lease, running);
                    entry.stage = Stage::Ready { ports };
                    return self.journal.save(lease.lease, &entry);
                }
                Err(_) if ports.are_free() => (),
                Err(_) => return Err(EmulatorError::Unconfirmed),
            }
        }
        self.finish_reclaim(lease, entry, true).await?;
        Err(EmulatorError::BootFailed)
    }

    /// # Errors
    /// A stale generation or unproven process exit and removal cannot report clean.
    pub async fn reclaim(
        &mut self,
        lease: LeaseKey,
        mut progress: impl FnMut(EmulatorStage),
    ) -> Result<(), EmulatorError> {
        let entry = self.journal.exact(lease)?;
        if matches!(entry.stage, Stage::Clean { .. }) {
            return Ok(());
        }
        let boot_failed = matches!(
            entry.stage,
            Stage::Reclaiming {
                boot_failed: true,
                ..
            }
        );
        progress(EmulatorStage::Reclaiming);
        self.finish_reclaim(lease, entry, boot_failed).await
    }

    async fn finish_reclaim(
        &mut self,
        lease: LeaseKey,
        mut entry: Entry,
        boot_failed: bool,
    ) -> Result<(), EmulatorError> {
        let ports = entry.stage.ports();
        let allow_missing = entry.stage.delete_started();
        entry.stage = Stage::Reclaiming {
            ports,
            delete_started: allow_missing,
            boot_failed,
        };
        self.journal.save(lease.lease, &entry)?;
        if let Some(process) = self.running.get_mut(&lease.lease) {
            process.stop().await?;
            self.running.remove(&lease.lease);
        }
        if ports.is_some_and(|ports| !ports.are_free()) {
            return Err(EmulatorError::Unconfirmed);
        }
        let scope = self.journal.scope(&entry)?;
        if scope.absent()? {
            if !allow_missing {
                return Err(EmulatorError::Unconfirmed);
            }
        } else {
            if let Some(binding) = entry.binding {
                scope.verify_bound(binding)?;
            } else {
                entry.binding = Some(scope.verify_creation(&entry.spec)?);
            }
            entry.stage = Stage::Reclaiming {
                ports,
                delete_started: true,
                boot_failed,
            };
            self.journal.save(lease.lease, &entry)?;
            self.sdk.delete(&scope).await?;
        }
        entry.stage = Stage::Clean { boot_failed };
        self.journal.save(lease.lease, &entry)
    }

    /// Captures one image for a trusted node-local caller holding live screenshot authority.
    /// The caller checks its viewing permission and the sign-in placeholder before requesting it.
    /// # Errors
    /// Refuses a stale generation, ended lease, expired permit, or unverified image.
    pub async fn capture_screenshot(
        &mut self,
        lease: LeaseKey,
        authority_until: Instant,
    ) -> Result<EmulatorScreenshot, EmulatorError> {
        let deadline = screenshot::deadline(authority_until).ok_or(EmulatorError::Ended)?;
        let entry = self.journal.exact(lease)?;
        if !matches!(entry.stage, Stage::Ready { .. }) {
            return Err(EmulatorError::Ended);
        }
        let scope = self.journal.scope(&entry)?;
        scope.verify_bound(entry.binding.ok_or(EmulatorError::Ownership)?)?;
        let owned = self
            .running
            .get_mut(&lease.lease)
            .ok_or(EmulatorError::Unconfirmed)?;
        tokio::time::timeout_at(deadline, async {
            let png = self.sdk.capture(&scope, owned).await?;
            let screenshot = tokio::task::spawn_blocking(move || screenshot::decode(png))
                .await
                .map_err(|_| EmulatorError::Tool)?
                .ok_or(EmulatorError::Tool)?;
            scope.verify_bound(entry.binding.ok_or(EmulatorError::Ownership)?)?;
            if Instant::now() >= deadline {
                return Err(EmulatorError::Unconfirmed);
            }
            Ok(screenshot)
        })
        .await
        .map_err(|_| EmulatorError::Unconfirmed)?
    }

    /// Continue only cleanup that already crossed the local lease fence.
    pub async fn resume_reclaims(&mut self) -> Vec<(LeaseKey, Result<(), EmulatorError>)> {
        let mut outcomes = Vec::new();
        for lease in self.journal.interrupted() {
            outcomes.push((lease, self.reclaim(lease, |_| {}).await));
        }
        outcomes
    }
}
