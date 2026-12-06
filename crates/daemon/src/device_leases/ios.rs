//! TH136. Provision or reclaim one leased iOS simulator in Anima's private device set.

mod ledger;
mod screen;
mod simulator;
#[cfg(test)]
mod tests;

use std::num::NonZeroU32;
use std::path::Path;
use uuid::Uuid;

use daemon_core::inventory::mobile::{Apple, Probe};
use serde::{Deserialize, Serialize};

pub use super::screenshot::DeviceScreenshot as SimulatorScreenshot;
use crate::config::home::Home;
use ledger::{Entry, State, Store};
use simulator::Simctl;

const PREFIX: &str = "Anima Lease ";

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct LeaseGeneration {
    lease: Uuid,
    generation: NonZeroU32,
}

impl LeaseGeneration {
    pub(crate) const fn ids(self) -> (Uuid, NonZeroU32) {
        (self.lease, self.generation)
    }

    /// # Errors
    /// Refuses an invalid lease identifier or generation.
    pub const fn new(lease: Uuid, generation: NonZeroU32) -> Result<Self, SimulatorError> {
        if lease.is_nil() {
            return Err(SimulatorError::Lease);
        }
        Ok(Self { lease, generation })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimulatorSpec {
    runtime: String,
    device_type: String,
}

impl SimulatorSpec {
    /// # Errors
    /// Refuses a non-iOS runtime or a malformed Apple identifier.
    pub fn new(runtime: String, device_type: String) -> Result<Self, SimulatorError> {
        let spec = Self {
            runtime,
            device_type,
        };
        if !spec.valid() {
            return Err(SimulatorError::Selection);
        }
        Ok(spec)
    }

    fn valid(&self) -> bool {
        identifier(&self.runtime, "com.apple.CoreSimulator.SimRuntime.iOS-")
            && identifier(&self.device_type, "com.apple.CoreSimulator.SimDeviceType.")
    }

    fn installed(&self, installed: Apple) -> bool {
        let (Probe::Read(runtimes), Probe::Read(types)) =
            (installed.simulator_runtimes, installed.device_types)
        else {
            return false;
        };
        runtimes
            .entries
            .iter()
            .any(|each| each.available && each.identifier == self.runtime)
            && types
                .entries
                .iter()
                .any(|each| each.identifier == self.device_type)
    }
}

fn identifier(value: &str, prefix: &str) -> bool {
    value.strip_prefix(prefix).is_some_and(|suffix| {
        !suffix.is_empty()
            && value.len() <= 160
            && suffix
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_'))
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimulatorStage {
    Provisioning,
    Booting,
    Reclaiming,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SimulatorError {
    #[error("invalid lease identity")]
    Lease,
    #[error("the simulator selection is unavailable")]
    Selection,
    #[error("the lease generation or simulator selection differs")]
    Conflict,
    #[error("the simulator lease is no longer eligible")]
    Ended,
    #[error("the simulator ledger is unavailable")]
    Storage,
    #[error("the simulator ledger is already held")]
    Busy,
    #[error("the simulator tool is unavailable")]
    Tool,
    #[error("the simulator step timed out")]
    TimedOut,
    #[error("the simulator tool returned an invalid response")]
    InvalidResponse,
    #[error("the original simulator identity cannot be verified")]
    Ownership,
    #[error("the simulator did not boot and was reclaimed")]
    BootFailed,
    #[error("the simulator creation or reclaim remains unconfirmed")]
    Unconfirmed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulatorReady {
    pub lease: LeaseGeneration,
}

#[derive(Debug)]
pub struct SimulatorLeases {
    store: Store,
    tool: Simctl,
}

impl SimulatorLeases {
    pub(crate) fn screen_ready(&self) -> impl Iterator<Item = LeaseGeneration> + '_ {
        self.store.screen_ready()
    }

    /// # Errors
    /// Refuses an insecure, busy, or unreadable simulator store.
    pub fn open(home: &Home) -> Result<Self, SimulatorError> {
        let store = Store::open(home.dir())?;
        let tool = Simctl::host(store.device_set())?;
        Ok(Self { store, tool })
    }

    /// Returns the installed iOS runtime/type catalogue, with no simulator identifiers.
    pub async fn inventory(&self) -> Apple {
        self.tool.inventory().await
    }

    /// # Errors
    /// Refuses a stale or ended lease, unavailable selection, or unconfirmed simulator.
    pub async fn prepare(
        &mut self,
        lease: LeaseGeneration,
        spec: SimulatorSpec,
        mut report: impl FnMut(SimulatorStage),
    ) -> Result<SimulatorReady, SimulatorError> {
        let current = self.store.entry(lease)?;
        let mut entry = match current {
            Some(entry) if entry.spec == spec => entry,
            Some(_) => return Err(SimulatorError::Conflict),
            None => {
                if !spec.installed(self.inventory().await) {
                    return Err(SimulatorError::Selection);
                }
                report(SimulatorStage::Provisioning);
                let entry = Entry::creating(lease, spec);
                self.store.save(lease.lease, &entry)?;
                let device = self.tool.create(&entry.name(), &entry.spec).await?;
                self.adopt(lease, entry, Some(device)).await?
            }
        };
        let device = match entry.state {
            State::Creating => {
                report(SimulatorStage::Provisioning);
                entry = self.adopt(lease, entry, None).await?;
                entry.state.device().ok_or(SimulatorError::Ownership)?
            }
            State::Owned { device, .. } | State::Ready { device } => device,
            State::Clean { boot_failed: true } => return Err(SimulatorError::BootFailed),
            State::Reclaiming { .. } | State::Clean { .. } => return Err(SimulatorError::Ended),
        };
        if matches!(entry.state, State::Ready { .. }) {
            self.tool.require_booted(&entry, device).await?;
            return Ok(SimulatorReady { lease });
        }
        report(SimulatorStage::Booting);
        self.boot(lease, entry, device).await
    }

    async fn adopt(
        &mut self,
        lease: LeaseGeneration,
        mut entry: Entry,
        expected: Option<Uuid>,
    ) -> Result<Entry, SimulatorError> {
        let Some(observed) = self.tool.find(&entry, expected).await? else {
            return Err(SimulatorError::Unconfirmed);
        };
        entry.state = State::Owned {
            device: observed.udid,
            boots: 0,
        };
        self.store.save(lease.lease, &entry)?;
        Ok(entry)
    }

    async fn boot(
        &mut self,
        lease: LeaseGeneration,
        mut entry: Entry,
        device: Uuid,
    ) -> Result<SimulatorReady, SimulatorError> {
        let State::Owned { boots, .. } = entry.state else {
            return Err(SimulatorError::Ended);
        };
        for attempt in boots..2 {
            self.tool
                .find(&entry, Some(device))
                .await?
                .ok_or(SimulatorError::Ownership)?;
            entry.state = State::Owned {
                device,
                boots: attempt + 1,
            };
            self.store.save(lease.lease, &entry)?;
            if self.tool.boot_and_wait(device).await.is_ok() {
                self.tool.require_booted(&entry, device).await?;
                entry.state = State::Ready { device };
                self.store.save(lease.lease, &entry)?;
                return Ok(SimulatorReady { lease });
            }
            self.tool.shutdown_if_owned(&entry, device).await?;
        }
        self.finish_reclaim(lease, entry, true).await?;
        Err(SimulatorError::BootFailed)
    }

    /// # Errors
    /// A stale generation or unconfirmed cleanup cannot report clean.
    pub async fn reclaim(
        &mut self,
        lease: LeaseGeneration,
        mut report: impl FnMut(SimulatorStage),
    ) -> Result<(), SimulatorError> {
        let entry = self.store.reclaim_entry(lease)?;
        if matches!(entry.state, State::Clean { .. }) {
            return Ok(());
        }
        report(SimulatorStage::Reclaiming);
        let boot_failed = matches!(
            entry.state,
            State::Reclaiming {
                boot_failed: true,
                ..
            }
        );
        self.finish_reclaim(lease, entry, boot_failed).await
    }

    async fn finish_reclaim(
        &mut self,
        lease: LeaseGeneration,
        mut entry: Entry,
        boot_failed: bool,
    ) -> Result<(), SimulatorError> {
        let device = entry.state.device();
        entry.state = State::Reclaiming {
            device,
            boot_failed,
        };
        self.store.save(lease.lease, &entry)?;
        let device = if let Some(device) = device {
            device
        } else {
            let observed = self
                .tool
                .find(&entry, None)
                .await?
                .ok_or(SimulatorError::Unconfirmed)?;
            entry.state = State::Reclaiming {
                device: Some(observed.udid),
                boot_failed,
            };
            self.store.save(lease.lease, &entry)?;
            observed.udid
        };
        self.tool.delete_owned(&entry, device).await?;
        entry.state = State::Clean { boot_failed };
        self.store.save(lease.lease, &entry)
    }

    /// Resumes cleanup already authorized and recorded before the daemon stopped.
    /// Preparing or ready leases still need a fresh work item from the authenticated hub.
    pub async fn resume_reclaims(&mut self) -> Vec<(LeaseGeneration, Result<(), SimulatorError>)> {
        let mut results = Vec::new();
        for lease in self.store.interrupted_reclaims() {
            results.push((lease, self.reclaim(lease, |_| {}).await));
        }
        results
    }

    /// # Errors
    /// A mismatched generation or unreadable ledger cannot identify the owner.
    pub fn owns(&self, lease: LeaseGeneration) -> Result<bool, SimulatorError> {
        match self.store.reclaim_entry(lease) {
            Ok(_) => Ok(true),
            Err(SimulatorError::Lease) => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// The private device set for trusted node-local consumers of a checked target.
    #[must_use]
    pub fn device_set(&self) -> &Path {
        self.tool.device_set()
    }

    /// # Errors
    /// Refuses a stale, missing, or nonready device. The caller must check live hub authority too.
    pub async fn ready_device(&self, lease: LeaseGeneration) -> Result<Uuid, SimulatorError> {
        let entry = self.store.reclaim_entry(lease)?;
        let State::Ready { device } = entry.state else {
            return Err(SimulatorError::Ended);
        };
        self.tool.require_booted(&entry, device).await?;
        Ok(device)
    }
}
