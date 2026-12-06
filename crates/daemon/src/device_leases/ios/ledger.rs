//! Crash-durable simulator ownership and a lock held for the adapter's lifetime.

use std::collections::BTreeMap;
use std::fs::File;
use std::num::NonZeroU32;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{LeaseGeneration, PREFIX, SimulatorError, SimulatorSpec};
use crate::config::{home::Home, private_file};

const LIMIT: usize = 8 * 1024 * 1024;
const MAX_LEASES: usize = 16_384;
const FILE: &str = "simulators.json";
const SCREENSHOTS: &str = "screenshot-staging";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    generation: NonZeroU32,
    nonce: Uuid,
    pub spec: SimulatorSpec,
    pub state: State,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(tag = "stage", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum State {
    Creating,
    Owned {
        device: Uuid,
        boots: u8,
    },
    Ready {
        device: Uuid,
    },
    Reclaiming {
        device: Option<Uuid>,
        boot_failed: bool,
    },
    Clean {
        boot_failed: bool,
    },
}

impl State {
    pub(super) const fn device(self) -> Option<Uuid> {
        match self {
            Self::Owned { device, .. } | Self::Ready { device } => Some(device),
            Self::Reclaiming { device, .. } => device,
            Self::Creating | Self::Clean { .. } => None,
        }
    }
}

impl Entry {
    pub(super) fn creating(lease: LeaseGeneration, spec: SimulatorSpec) -> Self {
        Self {
            generation: lease.generation,
            nonce: Uuid::now_v7(),
            spec,
            state: State::Creating,
        }
    }

    pub(super) fn name(&self) -> String {
        format!("{PREFIX}{}", self.nonce)
    }

    fn valid(&self) -> bool {
        !self.nonce.is_nil()
            && self.spec.valid()
            && self.state.device().is_none_or(|device| !device.is_nil())
            && !matches!(self.state, State::Owned { boots, .. } if boots > 2)
    }
}

#[derive(Debug)]
pub(super) struct Store {
    dir: PathBuf,
    set: PathBuf,
    screenshots: Result<PathBuf, SimulatorError>,
    lock: File,
    records: BTreeMap<Uuid, Entry>,
    blocked: bool,
}

impl Drop for Store {
    fn drop(&mut self) {
        // A child between fork and exec can briefly hold the same open file description.
        let _ = rustix::fs::flock(&self.lock, rustix::fs::FlockOperation::Unlock);
    }
}

impl Store {
    pub(super) fn open(home: &Path) -> Result<Self, SimulatorError> {
        use rustix::fs::{FlockOperation, Mode, OFlags, flock, open};

        if !home.is_absolute() {
            return Err(SimulatorError::Storage);
        }
        Home::at(home.to_owned())
            .ensure()
            .map_err(|_| SimulatorError::Storage)?;
        let dir = home.join("ios-simulator-leases");
        Home::at(dir.clone())
            .ensure()
            .map_err(|_| SimulatorError::Storage)?;
        let lock = open(
            dir.join("leases.lock"),
            OFlags::CREATE | OFlags::WRONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::RUSR | Mode::WUSR,
        )
        .map(File::from)
        .map_err(|_| SimulatorError::Storage)?;
        let owner = rustix::process::geteuid().as_raw();
        if !lock.metadata().is_ok_and(|metadata| {
            metadata.is_file()
                && metadata.nlink() == 1
                && !private_file::exposed(metadata.mode(), metadata.uid(), owner)
        }) || !private_file::no_grants(&lock).unwrap_or(false)
        {
            return Err(SimulatorError::Storage);
        }
        flock(&lock, FlockOperation::NonBlockingLockExclusive).map_err(|error| {
            if error == rustix::io::Errno::WOULDBLOCK {
                SimulatorError::Busy
            } else {
                SimulatorError::Storage
            }
        })?;
        let set = dir.join("device-set");
        Home::at(set.clone())
            .ensure()
            .map_err(|_| SimulatorError::Storage)?;
        let records = records(&dir.join(FILE))?;
        let screenshots = reset_screenshot_staging(&dir);
        Ok(Self {
            dir,
            set,
            screenshots,
            lock,
            records,
            blocked: false,
        })
    }

    pub(super) fn device_set(&self) -> &Path {
        &self.set
    }

    pub(super) fn screenshot_staging(&self) -> Result<&Path, SimulatorError> {
        self.screenshots.as_deref().map_err(|error| *error)
    }

    pub(super) fn entry(&self, lease: LeaseGeneration) -> Result<Option<Entry>, SimulatorError> {
        if self.blocked {
            return Err(SimulatorError::Storage);
        }
        let Some(entry) = self.records.get(&lease.lease) else {
            return Ok(None);
        };
        if entry.generation == lease.generation {
            return Ok(Some(entry.clone()));
        }
        if entry.generation < lease.generation && matches!(entry.state, State::Clean { .. }) {
            return Ok(None);
        }
        Err(SimulatorError::Conflict)
    }

    pub(super) fn reclaim_entry(&self, lease: LeaseGeneration) -> Result<Entry, SimulatorError> {
        if self.blocked {
            return Err(SimulatorError::Storage);
        }
        let entry = self
            .records
            .get(&lease.lease)
            .ok_or(SimulatorError::Lease)?;
        if entry.generation != lease.generation {
            return Err(SimulatorError::Conflict);
        }
        Ok(entry.clone())
    }

    pub(super) fn interrupted_reclaims(&self) -> Vec<LeaseGeneration> {
        self.records
            .iter()
            .filter_map(|(lease, entry)| {
                matches!(entry.state, State::Reclaiming { .. }).then_some(LeaseGeneration {
                    lease: *lease,
                    generation: entry.generation,
                })
            })
            .collect()
    }

    pub(super) fn screen_ready(&self) -> impl Iterator<Item = LeaseGeneration> + '_ {
        self.records.iter().rev().filter_map(|(lease, entry)| {
            (!self.blocked && matches!(entry.state, State::Ready { .. })).then_some(
                LeaseGeneration {
                    lease: *lease,
                    generation: entry.generation,
                },
            )
        })
    }

    pub(super) fn save(&mut self, lease: Uuid, entry: &Entry) -> Result<(), SimulatorError> {
        if self.blocked || (self.records.len() >= MAX_LEASES && !self.records.contains_key(&lease))
        {
            return Err(SimulatorError::Storage);
        }
        self.records.insert(lease, entry.clone());
        let bytes = serde_json::to_vec(&self.records).map_err(|_| SimulatorError::Storage)?;
        if bytes.len() > LIMIT || private_file::write(&self.dir, FILE, &bytes).is_err() {
            self.blocked = true;
            return Err(SimulatorError::Storage);
        }
        Ok(())
    }
}

fn reset_screenshot_staging(dir: &Path) -> Result<PathBuf, SimulatorError> {
    let staging = dir.join(SCREENSHOTS);
    // The store lock fences cleanup from another active capture.
    if let Err(error) = std::fs::remove_dir_all(&staging)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(SimulatorError::Storage);
    }
    Home::at(staging.clone())
        .ensure()
        .map_err(|_| SimulatorError::Storage)?;
    Ok(staging)
}

fn records(path: &Path) -> Result<BTreeMap<Uuid, Entry>, SimulatorError> {
    if std::fs::symlink_metadata(path)
        .is_ok_and(|metadata| !metadata.is_file() || metadata.nlink() != 1)
    {
        return Err(SimulatorError::Storage);
    }
    let stored = private_file::read_within(path, LIMIT).map_err(|_| SimulatorError::Storage)?;
    let Some(bytes) = stored else {
        return Ok(BTreeMap::new());
    };
    let records: BTreeMap<Uuid, Entry> =
        serde_json::from_slice(&bytes).map_err(|_| SimulatorError::Storage)?;
    if records.len() > MAX_LEASES
        || records
            .iter()
            .any(|(lease, entry)| lease.is_nil() || !entry.valid())
    {
        return Err(SimulatorError::Storage);
    }
    Ok(records)
}
