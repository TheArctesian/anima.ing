//! What the filesystem itself reports: errors for each member, space, and space by subvolume.
use std::{collections::BTreeMap, time::Duration};

use anima_os_disks::command;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Error, Result};

const UNREADABLE: Error = Error::Refused("The filesystem report could not be read.");

/// Errors since the counters were last reset.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Errors {
    pub read: u64,
    pub write: u64,
    pub corruption: u64,
}

impl Errors {
    pub fn add(&mut self, other: Self) {
        self.read = self.read.saturating_add(other.read);
        self.write = self.write.saturating_add(other.write);
        self.corruption = self.corruption.saturating_add(other.corruption);
    }
}

/// The counters by member: a device path, or `devid:<number>` for a member that is missing.
pub type Members = BTreeMap<String, Errors>;

pub fn members(mount: &str, limit: Duration) -> Result<Members> {
    parse_members(&report(&["device", "stats", mount], limit)?)
}

/// The filesystem mounted at exactly this path. The kernel answers, so no drive is read.
pub fn uuid(mount: &str, limit: Duration) -> Result<Uuid> {
    parse_uuid(&report(&["filesystem", "show", "--mounted", mount], limit)?).ok_or(UNREADABLE)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Space {
    pub total: u64,
    pub free: u64,
    pub missing: bool,
    /// Every block group keeps two copies on two drives.
    pub mirrored: bool,
}

pub fn space(mount: &str, limit: Duration) -> Result<Space> {
    parse_space(&report(&["filesystem", "usage", "-b", mount], limit)?).ok_or(UNREADABLE)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Subvolume {
    pub path: String,
    pub referenced: u64,
    pub exclusive: u64,
}

/// Space by subvolume, from the quota groups of the filesystem.
pub fn subvolumes(mount: &str, limit: Duration) -> Result<Vec<Subvolume>> {
    parse_subvolumes(&report(&["qgroup", "show", "--raw", mount], limit)?).ok_or(UNREADABLE)
}

pub fn report(arguments: &[&str], limit: Duration) -> Result<String> {
    match answer(arguments, limit)? {
        (0, text) => Ok(text),
        _ => Err(UNREADABLE),
    }
}

/// A report whose exit code is a part of what it says.
pub fn answer(arguments: &[&str], limit: Duration) -> Result<(u8, String)> {
    let (status, bytes) = command::observe("btrfs", arguments, limit)?;
    let text = String::from_utf8(bytes).map_err(|_| UNREADABLE)?;
    Ok((status, text))
}

fn parse_members(text: &str) -> Result<Members> {
    let mut members = Members::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (member, name, count) = counter(line).ok_or(UNREADABLE)?;
        let errors = members.entry(member.to_owned()).or_default();
        errors.add(match name {
            "read_io_errs" => Errors {
                read: count,
                ..Errors::default()
            },
            "write_io_errs" | "flush_io_errs" => Errors {
                write: count,
                ..Errors::default()
            },
            "corruption_errs" | "generation_errs" => Errors {
                corruption: count,
                ..Errors::default()
            },
            _ => Errors::default(),
        });
    }
    if members.is_empty() {
        Err(UNREADABLE)
    } else {
        Ok(members)
    }
}

/// One line such as `[/dev/sda2].write_io_errs    0`.
fn counter(line: &str) -> Option<(&str, &str, u64)> {
    let (member, rest) = line.strip_prefix('[')?.rsplit_once("].")?;
    let mut words = rest.split_whitespace();
    Some((member, words.next()?, words.next()?.parse().ok()?))
}

fn parse_space(text: &str) -> Option<Space> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.trim().strip_prefix(name))
            .and_then(|rest| rest.split_whitespace().next())
    };
    let bytes = |name: &str| field(name)?.parse::<u64>().ok();
    let ratio = hundredths(field("Data ratio:")?)?;
    let profiles: Vec<_> = text
        .lines()
        .filter_map(|line| line.split_once(": Size:")?.0.split_once(','))
        .map(|(_, profile)| profile)
        .collect();
    Some(Space {
        total: u64::try_from(u128::from(bytes("Device size:")?) * 100 / u128::from(ratio)).ok()?,
        free: bytes("Free (estimated):")?,
        missing: bytes("Device missing:")? > 0,
        mirrored: !profiles.is_empty() && profiles.iter().all(|profile| *profile == "RAID1"),
    })
}

/// Raw space for each stored byte, such as `1.40` while only part of the data has two copies.
fn hundredths(ratio: &str) -> Option<u64> {
    let (whole, part) = ratio.split_once('.')?;
    let ratio = whole.parse::<u64>().ok()?.checked_mul(100)? + part.parse::<u64>().ok()?;
    (part.len() == 2 && ratio >= 100).then_some(ratio)
}

fn parse_uuid(text: &str) -> Option<Uuid> {
    let (_, rest) = text.split_once(" uuid: ")?;
    Uuid::parse_str(rest.split_whitespace().next()?).ok()
}

fn parse_subvolumes(text: &str) -> Option<Vec<Subvolume>> {
    let mut lines = text.lines();
    if !lines
        .next()?
        .split_whitespace()
        .eq(["Qgroupid", "Referenced", "Exclusive", "Path"])
    {
        return None;
    }
    lines
        .filter(|line| line.starts_with("0/"))
        .map(subvolume)
        .collect()
}

/// One line such as `0/257    16384    8192   @persist`.
fn subvolume(line: &str) -> Option<Subvolume> {
    let word = |text: &'_ str| -> Option<(String, String)> {
        let (word, rest) = text.trim_start().split_once(char::is_whitespace)?;
        Some((word.to_owned(), rest.trim().to_owned()))
    };
    let (_, rest) = word(line)?;
    let (referenced, rest) = word(&rest)?;
    let (exclusive, path) = word(&rest)?;
    Some(Subvolume {
        path,
        referenced: referenced.parse().ok()?,
        exclusive: exclusive.parse().ok()?,
    })
}

#[cfg(test)]
mod tests;
