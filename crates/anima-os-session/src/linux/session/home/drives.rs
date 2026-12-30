//! The space, the data volumes and the drives, with the health that the timer last read.
use super::{
    part::Part,
    shape::{Disk, DiskHealth, Drives, MOST_DRIVES, Space, Volume, VolumeState, plain},
};
use crate::linux::{
    Error, Result, command,
    storage::{
        self, DriveReading, DriveReport, Role,
        age::{Age, DRIVES_LIMIT, since},
    },
};
use chrono::{DateTime, TimeDelta, Utc};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;
use tokio::time::timeout;

const MOST_NAME: usize = 64;
/// The timer reads the health every six hours. After a missed day a good result is not of now.
const HEALTH_FRESH: TimeDelta = TimeDelta::days(1);
/// Slow volumes or a slow report leave the space and the list of drives readable.
const EXTRA_LIMIT: Duration = Duration::from_secs(4);
const TEMPERATURE_FRESH: TimeDelta = TimeDelta::hours(1);

/// A line of `lsblk`.
#[derive(Deserialize)]
pub struct Block {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub size: Option<u64>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub rota: Option<bool>,
    pub tran: Option<String>,
    #[serde(default)]
    pub mountpoints: Vec<Option<String>>,
    #[serde(default)]
    pub children: Vec<Self>,
}

#[derive(Deserialize)]
struct Blocks {
    blockdevices: Vec<Block>,
}

#[derive(Deserialize)]
pub struct Observed {
    uuid: String,
    model: Option<String>,
    state: String,
    capacity: Option<Space>,
}

/// What the machine answered. The volumes and the report are absent when they were not read.
pub struct Answers {
    pub system: Space,
    pub blocks: Vec<Block>,
    pub volumes: Option<Vec<Observed>>,
    pub report: Option<DriveReport>,
}

pub async fn read() -> Result<Part<Drives>> {
    let system = nix::sys::statvfs::statvfs("/persist")
        .map_err(|_| Error::Refused("Persistent storage is unavailable."))?;
    let size = |blocks: u64| Some(blocks.saturating_mul(system.fragment_size()));
    let space = Space {
        used: size(system.blocks().saturating_sub(system.blocks_free())),
        available: size(system.blocks_available()),
        total: size(system.blocks()),
    };
    let (blocks, volumes, report) = tokio::join!(
        blocks(),
        timeout(EXTRA_LIMIT, storage::data_volumes()),
        timeout(EXTRA_LIMIT, storage::saved_drives()),
    );
    let answers = Answers {
        system: space,
        blocks: blocks?,
        volumes: volumes.ok().and_then(Result::ok).and_then(observed),
        report: report.ok().and_then(Result::ok).flatten(),
    };
    Ok(Drives::part(answers, Utc::now()))
}

async fn blocks() -> Result<Vec<Block>> {
    let columns = "NAME,TYPE,SIZE,MODEL,SERIAL,ROTA,TRAN,MOUNTPOINTS";
    let text = command::run("lsblk", &["-J", "-b", "-o", columns], None, 5).await?;
    Ok(serde_json::from_str::<Blocks>(&text)?.blockdevices)
}

fn observed(volumes: Value) -> Option<Vec<Observed>> {
    serde_json::from_value(volumes).ok()
}

impl Drives {
    /// Old health makes the whole part old, so that it cannot count towards a healthy machine.
    pub fn part(mut answers: Answers, now: DateTime<Utc>) -> Part<Self> {
        let age = answers
            .report
            .as_ref()
            .map(|report| Age::of(&report.read_at, DRIVES_LIMIT, now));
        if age == Some(Age::Unknown) {
            answers.report = None;
        }
        let at = |seconds| u64::try_from(now.timestamp() - seconds).unwrap_or_default();
        let value = Self::of(answers, now);
        match age {
            Some(Age::Stale { seconds }) => Part::Stale {
                at: at(seconds),
                value,
            },
            _ => Part::Known { at: at(0), value },
        }
    }

    fn of(answers: Answers, now: DateTime<Utc>) -> Self {
        let present: Vec<_> = answers
            .blocks
            .iter()
            .filter(|block| block.is_drive())
            .collect();
        let readings = answers
            .report
            .as_ref()
            .map_or(&[][..], |report| &report.drives);
        let mut disks: Vec<_> = present
            .iter()
            .map(|block| {
                let reading = one(readings.iter().filter(|reading| block.is(reading)));
                disk(block, reading, now)
            })
            .collect();
        let gone = readings.iter().filter(|reading| {
            reading.role != Role::Unused && !present.iter().any(|block| block.is(reading))
        });
        disks.extend(gone.map(missing));
        disks.sort_by_key(|disk| disk.health);
        let mut volumes = answers
            .volumes
            .map(|volumes| volumes.iter().map(volume).collect::<Vec<_>>());
        let mut more = disks.len().saturating_sub(MOST_DRIVES);
        disks.truncate(MOST_DRIVES);
        if let Some(volumes) = &mut volumes {
            volumes.sort_by_key(|volume| volume.state);
            more += volumes.len().saturating_sub(MOST_DRIVES);
            volumes.truncate(MOST_DRIVES);
        }
        Self {
            system: answers.system,
            volumes,
            disks,
            more,
        }
    }
}

impl Block {
    fn is_drive(&self) -> bool {
        self.kind == "disk"
            && self.size.is_some_and(|size| size > 0)
            && !["zram", "ram", "nbd", "fd"]
                .iter()
                .any(|prefix| self.name.starts_with(prefix))
            && !(self.name.starts_with("mmcblk") && self.name.contains("boot"))
    }

    fn mounted(&self) -> bool {
        self.mountpoints
            .iter()
            .flatten()
            .any(|path| !path.is_empty())
            || self.children.iter().any(Self::mounted)
    }

    /// The same drive as in the reading. A drive without a serial also needs the same size.
    fn is(&self, reading: &DriveReading) -> bool {
        let (own, read) = (
            trimmed(self.serial.as_ref()),
            trimmed(reading.serial.as_ref()),
        );
        trimmed(self.model.as_ref()) == trimmed(reading.model.as_ref())
            && own == read
            && (own.is_some() || self.size == reading.bytes)
    }

    fn kind(&self) -> Option<String> {
        let kind = match (self.tran.as_deref()?, self.rota?) {
            ("nvme", _) => "nvme",
            (_, true) => "hdd",
            (_, false) => "ssd",
        };
        Some(kind.to_owned())
    }
}

fn trimmed(text: Option<&String>) -> Option<&str> {
    text.map(String::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

/// Two drives that look the same share no reading.
fn one<'a>(mut found: impl Iterator<Item = &'a DriveReading>) -> Option<&'a DriveReading> {
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

fn disk(block: &Block, reading: Option<&DriveReading>, now: DateTime<Utc>) -> Disk {
    let age = reading
        .and_then(|reading| reading.health_at.as_deref())
        .and_then(|at| since(at, now));
    let health = match reading.map(|reading| reading.health) {
        // The drive is here, so a reading from when it was not here says nothing.
        None | Some(DiskHealth::Missing) => DiskHealth::Unknown,
        Some(DiskHealth::Good) if age.is_none_or(|age| age > HEALTH_FRESH) => DiskHealth::Unknown,
        Some(health) => health,
    };
    Disk {
        name: plain(&block.name, MOST_NAME).unwrap_or_else(|| "drive".to_owned()),
        kind: block.kind(),
        bytes: block.size,
        mounted: block.mounted(),
        health,
        temperature: reading
            .filter(|_| age.is_some_and(|age| age <= TEMPERATURE_FRESH))
            .and_then(|reading| reading.temperature_c),
    }
}

/// A drive that Anima OS uses and that is not connected any more.
fn missing(reading: &DriveReading) -> Disk {
    let model = reading.model.as_deref();
    Disk {
        name: model
            .and_then(|model| plain(model, MOST_NAME))
            .or_else(|| plain(&reading.id, MOST_NAME))
            .unwrap_or_else(|| "drive".to_owned()),
        kind: None,
        bytes: reading.bytes,
        mounted: false,
        health: DiskHealth::Missing,
        temperature: None,
    }
}

fn volume(observed: &Observed) -> Volume {
    let model = observed.model.as_deref();
    Volume {
        name: model
            .and_then(|model| plain(model, MOST_NAME))
            .or_else(|| plain(&observed.uuid, MOST_NAME))
            .unwrap_or_else(|| "volume".to_owned()),
        state: match observed.state.as_str() {
            "mounted" => VolumeState::Mounted,
            "not-mounted" => VolumeState::NotMounted,
            _ => VolumeState::Unknown,
        },
        space: observed.capacity.clone().unwrap_or_default(),
    }
}
