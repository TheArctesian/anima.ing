//! The push body: the points of one device, column by column (K8 Section 4).

pub(super) mod container_usage;

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    BatchAgentUsage, BatchBattery, BatchInterface, BatchInventory, BatchKeys, BatchMachineCheck,
    BatchOsUpdate, BatchUpdate, ContainerUsageBatch, DaemonBuild, KeyVersion, SessionReferences,
    SignIns, ThreadSummaries,
};
use crate::hardware::Hardware;
use crate::points::{Point, SeriesKey};
use crate::readings::{self, Drive};

/// `POST /daemon/v1/push` (K8 Section 4). Parsed as given; [`Batch::check`] says whether the
/// hub takes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<super::StorageReport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<super::LocationReport>,
    /// The device from `Enrolled`; it must be the token's device (MET-017).
    pub device: Uuid,
    pub series: Vec<BatchSeries>,
    pub points: Vec<BatchPoint>,
    /// The device's GPUs, sent after start and after each discovery; absent means unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpus: Option<Vec<BatchGpu>>,
    /// The device's drives, sent after start and when they change; absent means unchanged
    /// (MET-027). A daemon older than drives never sends it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drives: Option<Vec<BatchDrive>>,
    /// The batteries that power the device, sent after start and when one comes, goes or
    /// changes its state; absent means unchanged (MET-032). A device with no battery never
    /// sends it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batteries: Option<Vec<BatchBattery>>,
    /// The network interfaces of the device, sent after start and when they change; absent
    /// means unchanged (RA-075, TRL-004). A daemon older than R-911 never sends it.
    #[serde(
        rename = "networkInterfaces",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub network_interfaces: Option<Vec<BatchInterface>>,
    /// The device's tool inventory, sent after start and when a probe result changes; absent
    /// means unchanged (CAP-027, CAP-029). A daemon older than the inventory never sends it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inventory: Option<BatchInventory>,
    /// The Linux distribution ID (DEV-016); absent means unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distribution: Option<String>,
    /// The device's hardware values, sent with the inventory; absent means unchanged (CAP-032,
    /// R-165). A daemon older than them never sends it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hardware: Option<Hardware>,
    /// The latest observation of Docker containers read from this device’s control groups (R-820).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "container_usage::deserialize"
    )]
    pub containers: Option<ContainerUsageBatch>,
    /// The version of the `anima-daemon` that sent the batch (R-122, ROL-051). A daemon older
    /// than R-122 sends none, and a hub older than R-122 ignores it (K8 Section 1).
    #[serde(
        rename = "daemonVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub daemon_version: Option<String>,
    /// What the daemon says about its own program: a known version, its commit, its architecture
    /// and its updater (R-897, ROL-051). A daemon older than R-897 sends none, and a hub older
    /// than R-897 ignores it.
    #[serde(
        rename = "daemonBuild",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub daemon_build: Option<DaemonBuild>,
    /// The use of the AI agent programs: the daemon's state and the session days whose counts
    /// changed; absent means nothing new (R-135, AIS-019). A daemon older than R-135 never
    /// sends it.
    #[serde(
        rename = "agentUsage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub agent_usage: Option<BatchAgentUsage>,
    #[serde(
        rename = "agentThreads",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub agent_threads: Option<ThreadSummaries>,
    /// The references to the agent sessions of the node, the whole list; absent means unchanged
    /// (K8 Section 13.1, TH200). A daemon older than TH202 never sends it.
    #[serde(
        rename = "sessionReferences",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub session_references: Option<SessionReferences>,
    /// The sign-in state of each agent program of the node, the whole list; absent means
    /// unchanged (K8 Section 14.2, TH205). A daemon older than TH206 never sends it.
    #[serde(rename = "signIns", default, skip_serializing_if = "Option::is_none")]
    pub sign_ins: Option<SignIns>,
    /// The versions of the operational keys in the daemon's cache (K-E5 Section 2.1, R-147). A
    /// daemon without a key cache sends none and is told no keys; a hub older than R-147 ignores
    /// it (K8 Section 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<BatchKeys>,
    /// What the daemon says about its own update (K8 Section 8.1, R-139). A daemon that cannot
    /// update itself sends none (ROL-044); a hub older than R-139 ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update: Option<BatchUpdate>,
    /// What the updater of Anima OS says (K8 Section 4, R-905). Only a daemon whose updater is
    /// `anima_os` sends it; a hub older than R-905 ignores it.
    #[serde(rename = "osUpdate", default, skip_serializing_if = "Option::is_none")]
    pub os_update: Option<BatchOsUpdate>,
    /// The newest "Check this machine" of Anima OS, as identifiers and states only (K8 Section 4,
    /// AOS-048). Only a daemon whose updater is `anima_os` sends it; an older hub ignores it.
    #[serde(
        rename = "machineCheck",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub machine_check: Option<BatchMachineCheck>,
    /// What the daemon does about the sleep of the computer, in each batch (K8 Section 15). A
    /// daemon that does not take the setting never sends it.
    #[serde(
        rename = "keepAwake",
        default,
        deserialize_with = "super::keep_awake::read_or_none",
        skip_serializing_if = "Option::is_none"
    )]
    pub keep_awake: Option<super::BatchKeepAwake>,
}

/// The lists a batch announces besides its points, each `None` when unchanged (K8 Section 4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Announcements {
    pub storage: Option<super::StorageReport>,
    pub gpus: Option<Vec<BatchGpu>>,
    pub drives: Option<Vec<BatchDrive>>,
    pub batteries: Option<Vec<BatchBattery>>,
    pub network_interfaces: Option<Vec<BatchInterface>>,
    pub inventory: Option<BatchInventory>,
    pub distribution: Option<String>,
    pub hardware: Option<Hardware>,
    pub agent_usage: Option<BatchAgentUsage>,
    pub agent_threads: Option<ThreadSummaries>,
}

/// One column of a batch. `kind` is text, so a kind this hub does not know can be ignored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchSeries {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<u8>,
}

/// One row of a batch: the window ending at `at`, one entry per series, `null` for a series
/// with no sample in the window.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatchPoint {
    #[serde(with = "super::times")]
    pub at: DateTime<Utc>,
    pub mean: Vec<Option<f64>>,
    /// Present when some column has a maximum; non-null only for CPU and GPU use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<Vec<Option<f64>>>,
}

/// A GPU of the device (MET-006, MET-007).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchGpu {
    pub index: u8,
    pub name: String,
    pub vendor: GpuVendor,
    /// False for Intel and Apple, whose GPUs share system memory (MET-007).
    pub has_vram: bool,
}

/// A drive of the device and the operator's mounts on it (MET-027).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchDrive {
    pub name: String,
    pub kind: DriveKind,
    pub size_bytes: u64,
    /// Empty when the drive is not mounted.
    pub mounts: Vec<String>,
}

/// What a drive is made of, as a batch spells it. A kind a newer daemon knows and this hub
/// does not reads as `disk`, so the batch is not refused for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DriveKind {
    Nvme,
    Ssd,
    Hdd,
    #[serde(other)]
    Disk,
}

impl From<&Drive> for BatchDrive {
    fn from(drive: &Drive) -> Self {
        Self {
            name: drive.name.clone(),
            kind: match drive.kind {
                readings::DriveKind::Nvme => DriveKind::Nvme,
                readings::DriveKind::Ssd => DriveKind::Ssd,
                readings::DriveKind::Hdd => DriveKind::Hdd,
                readings::DriveKind::Disk => DriveKind::Disk,
            },
            size_bytes: drive.size_bytes,
            mounts: drive.mounts.clone(),
        }
    }
}

impl From<BatchDrive> for Drive {
    fn from(drive: BatchDrive) -> Self {
        Self {
            name: drive.name,
            kind: match drive.kind {
                DriveKind::Nvme => readings::DriveKind::Nvme,
                DriveKind::Ssd => readings::DriveKind::Ssd,
                DriveKind::Hdd => readings::DriveKind::Hdd,
                DriveKind::Disk => readings::DriveKind::Disk,
            },
            size_bytes: drive.size_bytes,
            mounts: drive.mounts,
        }
    }
}

/// Who made a GPU, as a batch spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Apple,
}

impl Batch {
    /// The batch of `points` for `device`: its series are every series of the points, in
    /// [`SeriesKey`] order, and a point holds `null` for a series it has no value of (K8
    /// Section 4). Give it the points of an [`Outgoing`](crate::points::Outgoing), and the
    /// GPUs, drives, batteries, inventory and agent usage to announce, if any.
    #[must_use]
    pub fn new<'a>(
        device: Uuid,
        points: impl IntoIterator<Item = &'a Point>,
        announced: Announcements,
    ) -> Self {
        let points: Vec<&Point> = points.into_iter().collect();
        let keys: BTreeSet<&SeriesKey> = points
            .iter()
            .flat_map(|point| point.values().keys())
            .collect();
        Self {
            device,
            series: keys.iter().map(|key| BatchSeries::of(key)).collect(),
            points: points
                .iter()
                .map(|point| BatchPoint::of(point, &keys))
                .collect(),
            gpus: announced.gpus,
            drives: announced.drives,
            batteries: announced.batteries,
            network_interfaces: announced.network_interfaces,
            inventory: announced.inventory,
            distribution: announced.distribution,
            hardware: announced.hardware,
            location: None,
            storage: announced.storage,
            containers: None,
            daemon_version: None,
            daemon_build: None,
            agent_usage: announced.agent_usage,
            agent_threads: announced.agent_threads,
            session_references: None,
            sign_ins: None,
            keys: None,
            update: None,
            os_update: None,
            machine_check: None,
            keep_awake: None,
        }
    }

    /// This batch, with the versions the daemon's key cache holds (K-E5 Section 2.1).
    #[must_use]
    pub fn with_keys(self, held: Vec<KeyVersion>) -> Self {
        Self {
            keys: Some(BatchKeys { held }),
            ..self
        }
    }

    /// This batch, with what the daemon says about its own update (K8 Section 8.1).
    #[must_use]
    pub fn with_update(self, update: BatchUpdate) -> Self {
        Self {
            update: Some(update),
            ..self
        }
    }

    /// This batch, signed with the build of the daemon that sends it, and with its release
    /// version when the build has one (R-122, R-897).
    #[must_use]
    pub fn from_daemon(self, build: DaemonBuild, version: Option<&str>) -> Self {
        Self {
            daemon_version: version.map(str::to_owned),
            daemon_build: Some(build),
            ..self
        }
    }
}

impl BatchSeries {
    fn of(key: &SeriesKey) -> Self {
        Self {
            kind: key.kind().as_str().to_owned(),
            label: key.label().map(str::to_owned),
            gpu: key.gpu(),
        }
    }
}

impl BatchPoint {
    fn of(point: &Point, keys: &BTreeSet<&SeriesKey>) -> Self {
        let values = point.values();
        let mean = keys
            .iter()
            .map(|key| values.get(*key).map(|summary| summary.mean))
            .collect();
        let max: Vec<Option<f64>> = keys
            .iter()
            .map(|key| values.get(*key).and_then(|summary| summary.max))
            .collect();
        Self {
            at: point.at(),
            mean,
            max: max.iter().any(Option::is_some).then_some(max),
        }
    }
}
