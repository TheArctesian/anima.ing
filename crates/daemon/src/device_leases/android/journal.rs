//! Durable generation and process-port ownership for private AVDs.

use std::collections::BTreeMap;
use std::fs::File;
use std::num::NonZeroU32;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{EmulatorError, EmulatorSpec, LeaseKey, sdk::PortPair};
use crate::config::{home::Home, private_file};

const FILE: &str = "emulators.json";
const LIMIT: usize = 4 * 1024 * 1024;
const MAX: usize = 8192;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    generation: NonZeroU32,
    token: Uuid,
    pub spec: EmulatorSpec,
    pub stage: Stage,
    #[serde(default)]
    pub binding: Option<FolderIdentity>,
    pub boots: u8,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(tag = "stage", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Stage {
    Creating,
    Created,
    Launching {
        ports: PortPair,
    },
    Ready {
        ports: PortPair,
    },
    Reclaiming {
        ports: Option<PortPair>,
        delete_started: bool,
        boot_failed: bool,
    },
    Clean {
        boot_failed: bool,
    },
}

impl Stage {
    pub(super) const fn ports(self) -> Option<PortPair> {
        match self {
            Self::Launching { ports } | Self::Ready { ports } => Some(ports),
            Self::Reclaiming { ports, .. } => ports,
            _ => None,
        }
    }

    pub(super) const fn delete_started(self) -> bool {
        matches!(
            self,
            Self::Reclaiming {
                delete_started: true,
                ..
            }
        )
    }
}

impl Entry {
    pub(super) fn new(lease: LeaseKey, spec: EmulatorSpec) -> Self {
        Self {
            generation: lease.generation,
            token: Uuid::now_v7(),
            spec,
            stage: Stage::Creating,
            binding: None,
            boots: 0,
        }
    }

    fn accepted(&self) -> bool {
        !self.token.is_nil()
            && self.spec.valid()
            && self.boots <= 2
            && self.stage.ports().is_none_or(PortPair::valid)
    }
}

#[derive(Debug)]
pub(super) struct Journal {
    path: PathBuf,
    lock: File,
    entries: BTreeMap<Uuid, Entry>,
    blocked: bool,
}

impl Drop for Journal {
    fn drop(&mut self) {
        let _ = rustix::fs::flock(&self.lock, rustix::fs::FlockOperation::Unlock);
    }
}

impl Journal {
    pub(super) fn open(home: &Path) -> Result<Self, EmulatorError> {
        if !home.is_absolute() {
            return Err(EmulatorError::Storage);
        }
        let path = home.join("android-emulator-leases");
        owned_dir(&path)?;
        let lock = lock(&path)?;
        let entries = read_entries(&path.join(FILE))?;
        Ok(Self {
            path,
            lock,
            entries,
            blocked: false,
        })
    }

    pub(super) fn scope(&self, entry: &Entry) -> Result<Scope, EmulatorError> {
        let name = format!("anima_{}", entry.token.simple());
        let root = self.path.join(&name);
        owned_dir(&root)?;
        let avds = root.join("avds");
        owned_dir(&avds)?;
        Ok(Scope { root, avds, name })
    }

    pub(super) fn find(&self, lease: LeaseKey) -> Result<Option<Entry>, EmulatorError> {
        if self.blocked || lease.lease.is_nil() {
            return Err(EmulatorError::Storage);
        }
        let Some(entry) = self.entries.get(&lease.lease) else {
            return Ok(None);
        };
        if entry.generation == lease.generation {
            return Ok(Some(entry.clone()));
        }
        if entry.generation < lease.generation && matches!(entry.stage, Stage::Clean { .. }) {
            return Ok(None);
        }
        Err(EmulatorError::Conflict)
    }

    pub(super) fn exact(&self, lease: LeaseKey) -> Result<Entry, EmulatorError> {
        if self.blocked {
            return Err(EmulatorError::Storage);
        }
        let entry = self.entries.get(&lease.lease).ok_or(EmulatorError::Lease)?;
        if entry.generation != lease.generation {
            return Err(EmulatorError::Conflict);
        }
        Ok(entry.clone())
    }

    pub(super) fn save(&mut self, lease: Uuid, entry: &Entry) -> Result<(), EmulatorError> {
        if self.blocked || (self.entries.len() >= MAX && !self.entries.contains_key(&lease)) {
            return Err(EmulatorError::Storage);
        }
        self.entries.insert(lease, entry.clone());
        let bytes = serde_json::to_vec(&self.entries)
            .ok()
            .filter(|bytes| bytes.len() <= LIMIT);
        if bytes.is_none_or(|bytes| private_file::write(&self.path, FILE, &bytes).is_err()) {
            self.blocked = true;
            return Err(EmulatorError::Storage);
        }
        Ok(())
    }

    pub(super) fn interrupted(&self) -> Vec<LeaseKey> {
        self.entries
            .iter()
            .filter_map(|(lease, entry)| {
                matches!(entry.stage, Stage::Reclaiming { .. }).then_some(LeaseKey {
                    lease: *lease,
                    generation: entry.generation,
                })
            })
            .collect()
    }

    pub(super) fn screen_ready(&self) -> impl Iterator<Item = LeaseKey> + '_ {
        self.entries.iter().filter_map(|(lease, entry)| {
            (!self.blocked && entry.binding.is_some() && matches!(entry.stage, Stage::Ready { .. }))
                .then_some(LeaseKey {
                    lease: *lease,
                    generation: entry.generation,
                })
        })
    }
}

fn owned_dir(path: &Path) -> Result<(), EmulatorError> {
    Home::at(path.to_owned())
        .ensure()
        .map_err(|_| EmulatorError::Storage)
}

fn lock(path: &Path) -> Result<File, EmulatorError> {
    use rustix::fs::{FlockOperation, Mode, OFlags, flock, open};

    let file = open(
        path.join("leases.lock"),
        OFlags::CREATE | OFlags::WRONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::RUSR | Mode::WUSR,
    )
    .map(File::from)
    .map_err(|_| EmulatorError::Storage)?;
    let owner = rustix::process::geteuid().as_raw();
    if !file.metadata().is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.nlink() == 1
            && !private_file::exposed(metadata.mode(), metadata.uid(), owner)
    }) || !private_file::no_grants(&file).unwrap_or(false)
    {
        return Err(EmulatorError::Storage);
    }
    flock(&file, FlockOperation::NonBlockingLockExclusive).map_err(|error| {
        if error == rustix::io::Errno::WOULDBLOCK {
            EmulatorError::Busy
        } else {
            EmulatorError::Storage
        }
    })?;
    Ok(file)
}

fn read_entries(path: &Path) -> Result<BTreeMap<Uuid, Entry>, EmulatorError> {
    let existing = std::fs::symlink_metadata(path);
    if existing.is_ok_and(|metadata| !metadata.is_file() || metadata.nlink() != 1) {
        return Err(EmulatorError::Storage);
    }
    let Some(bytes) = private_file::read_within(path, LIMIT).map_err(|_| EmulatorError::Storage)?
    else {
        return Ok(BTreeMap::new());
    };
    let entries: BTreeMap<Uuid, Entry> =
        serde_json::from_slice(&bytes).map_err(|_| EmulatorError::Storage)?;
    if entries.len() > MAX
        || entries
            .iter()
            .any(|(lease, entry)| lease.is_nil() || !entry.accepted())
    {
        return Err(EmulatorError::Storage);
    }
    Ok(entries)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FolderIdentity {
    device: u64,
    inode: u64,
}

pub(super) struct Scope {
    pub root: PathBuf,
    pub avds: PathBuf,
    pub name: String,
}

impl Scope {
    pub(super) fn device(&self) -> PathBuf {
        self.avds.join(format!("{}.avd", self.name))
    }

    fn descriptor(&self) -> PathBuf {
        self.avds.join(format!("{}.ini", self.name))
    }

    pub(super) fn absent(&self) -> Result<bool, EmulatorError> {
        let missing = |path| match std::fs::symlink_metadata(path) {
            Ok(_) => Ok(false),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
            Err(_) => Err(EmulatorError::Storage),
        };
        Ok(missing(self.descriptor())? && missing(self.device())?)
    }

    pub(super) fn verify_creation(
        &self,
        spec: &EmulatorSpec,
    ) -> Result<FolderIdentity, EmulatorError> {
        let identity = self.current_identity()?;
        let config = bounded_ini(&self.device().join("config.ini"))?;
        let installed = spec.image.replace(';', "/");
        if value(&config, "hw.device.name") != Some(spec.device_type.as_str())
            || value(&config, "image.sysdir.1").map(|path| path.trim_end_matches('/'))
                != Some(&installed)
        {
            return Err(EmulatorError::Ownership);
        }
        Ok(identity)
    }

    pub(super) fn verify_bound(&self, expected: FolderIdentity) -> Result<(), EmulatorError> {
        if self.current_identity()? != expected {
            return Err(EmulatorError::Ownership);
        }
        Ok(())
    }

    fn current_identity(&self) -> Result<FolderIdentity, EmulatorError> {
        let path = self.device();
        let metadata = std::fs::symlink_metadata(&path).map_err(|_| EmulatorError::Ownership)?;
        let descriptor = bounded_ini(&self.descriptor())?;
        if !metadata.is_dir() || value(&descriptor, "path") != path.to_str() {
            return Err(EmulatorError::Ownership);
        }
        Ok(FolderIdentity {
            device: metadata.dev(),
            inode: metadata.ino(),
        })
    }
}

fn bounded_ini(path: &Path) -> Result<String, EmulatorError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|_| EmulatorError::Ownership)?;
    if !metadata.is_file() || metadata.nlink() != 1 {
        return Err(EmulatorError::Ownership);
    }
    let file = File::open(path).map_err(|_| EmulatorError::Ownership)?;
    let bytes =
        private_file::read_limited(file, 32 * 1024).map_err(|_| EmulatorError::Ownership)?;
    std::str::from_utf8(&bytes)
        .map(str::to_owned)
        .map_err(|_| EmulatorError::Ownership)
}

fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut entries = text.lines().filter_map(|line| {
        let (each, value) = line.split_once('=')?;
        (each == key).then_some(value)
    });
    let first = entries.next()?;
    entries.next().is_none().then_some(first)
}
