//! The last sample that the observer of the system published for the console.
use super::{
    part::{Part, Reason},
    shape::Readings,
};
use crate::linux::Result;
use serde::Deserialize;
use std::{
    fs::OpenOptions,
    io::{self, Read as _},
    os::unix::fs::OpenOptionsExt as _,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const SOURCE: &str = "/run/anima-observation/console.json";
const FRAME_LIMIT: u64 = 16_384;
/// The observer writes every five seconds.
const FRESH: Duration = Duration::from_secs(15);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    schema: u8,
    cpu: Option<f64>,
    memory_total: Option<u64>,
    memory_used: Option<u64>,
    uptime: Option<u64>,
}

pub fn read(path: &Path, now: SystemTime) -> Result<Part<Readings>> {
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(NOT_REPORTED),
        Err(error) => return Err(error.into()),
    };
    let facts = file.metadata()?;
    if !facts.is_file() || facts.len() > FRAME_LIMIT {
        return Ok(NOT_REPORTED);
    }
    let written = facts.modified()?;
    let mut bytes = Vec::new();
    file.take(FRAME_LIMIT).read_to_end(&mut bytes)?;
    let snapshot: Snapshot = serde_json::from_slice(&bytes)?;
    if snapshot.schema != 1 {
        return Ok(NOT_REPORTED);
    }
    let at = written
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let value = readings(&snapshot);
    // A sample from the future is as old as one that nobody can date.
    let fresh = now.duration_since(written).is_ok_and(|age| age <= FRESH);
    Ok(if fresh {
        Part::Known { at, value }
    } else {
        Part::Stale { at, value }
    })
}

const NOT_REPORTED: Part<Readings> = Part::Unavailable {
    reason: Reason::NotReported,
};

fn readings(snapshot: &Snapshot) -> Readings {
    let memory = snapshot.memory_used.zip(snapshot.memory_total);
    Readings {
        cpu: snapshot.cpu.filter(|cpu| (0.0..=100.0).contains(cpu)),
        memory_percent: memory.and_then(|(used, total)| percent(used, total)),
        memory_used: snapshot.memory_used,
        memory_total: snapshot.memory_total,
        uptime: snapshot.uptime,
    }
}

/// To one decimal; `None` when the whole is zero or smaller than the part.
pub fn percent(part: u64, whole: u64) -> Option<f64> {
    if whole == 0 || part > whole {
        return None;
    }
    let tenths = u128::from(part) * 1000 / u128::from(whole);
    u32::try_from(tenths)
        .ok()
        .map(|tenths| f64::from(tenths) / 10.0)
}
