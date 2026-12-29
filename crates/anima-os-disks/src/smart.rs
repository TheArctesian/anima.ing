//! One full read of what a drive reports about itself, through `smartctl`.
mod report;
mod selftest;
#[cfg(test)]
mod tests;

use crate::{Error, command, condition::Condition, disks::Disk};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// The exit status that smartctl is told to use for a drive it did not wake. Bits 0 and 1
/// together mean nothing else.
const ASLEEP: u8 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub condition: Condition,
    pub temperature: Option<i64>,
    pub wear_percent: Option<u64>,
    pub last_test: Option<SelfTest>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelfTest {
    pub kind: Kind,
    pub result: TestResult,
    /// How long ago the test ended, in hours that the drive was powered.
    pub hours_ago: Option<u64>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Short,
    Long,
    Other,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TestResult {
    Passed,
    Failed,
    Stopped,
    Running,
}

/// What came back from one read.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Read(Reading),
    /// The drive was asleep and stayed asleep.
    Asleep,
}

impl Reading {
    fn unknown(reason: &str) -> Self {
        Self {
            condition: Condition::unknown(reason),
            temperature: None,
            wear_percent: None,
            last_test: None,
        }
    }
}

/// Read one drive within `limit`, without waking it. A drive that cannot answer is a reading
/// with an unknown condition, not an error.
#[must_use]
pub fn read(disk: &Disk, limit: Duration) -> Outcome {
    if virtual_drive(disk) {
        return Outcome::Read(Reading::unknown("virtual-drive"));
    }
    if crate::disks::validate_node(disk).is_err() {
        return Outcome::Read(Reading::unknown("unreadable"));
    }
    match command::observe("smartctl", &arguments(disk), limit) {
        Ok((status, bytes)) => assess(disk.tran.as_deref() == Some("usb"), status, &bytes),
        Err(Error::CommandTimeout(_)) => Outcome::Read(Reading::unknown("timed-out")),
        Err(_) => Outcome::Read(Reading::unknown("unreadable")),
    }
}

/// smartctl opens the drive for reading, asks for its power state and stops there when it sleeps.
/// Naming the type of a SATA drive avoids the commands that find it, which could wake the drive.
fn arguments(disk: &Disk) -> Vec<&str> {
    let mut arguments = vec!["--json", "--all"];
    if !disk.path.starts_with("/dev/nvme") {
        arguments.push("--nocheck=standby,3");
    }
    if disk.tran.as_deref() == Some("sata") {
        arguments.push("--device=sat");
    }
    arguments.push(&disk.path);
    arguments
}

fn virtual_drive(disk: &Disk) -> bool {
    disk.tran.as_deref() == Some("virtio")
        || ["/dev/vd", "/dev/xvd"]
            .iter()
            .any(|prefix| disk.path.starts_with(prefix))
}

fn assess(usb: bool, status: u8, bytes: &[u8]) -> Outcome {
    if status == ASLEEP {
        return Outcome::Asleep;
    }
    let Ok(report) = serde_json::from_slice(bytes) else {
        return Outcome::Read(Reading::unknown("unreadable"));
    };
    let mut reading = report::read(status, &report);
    // Many adapters answer for themselves and hide the drive behind them.
    if usb && reading.condition == Condition::unknown("not-supported") {
        reading.condition = Condition::unknown("usb-adapter");
    }
    Outcome::Read(reading)
}
