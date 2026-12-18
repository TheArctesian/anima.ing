//! Format 2 of the signed feed (AOS-027): the target, the floors and the withdrawn versions of one
//! feed. It sits at its own address (`feed-2.json`) beside the format 1 `latest.json`, which stays
//! for the devices whose updater reads only format 1. Members that this updater does not know are
//! ignored, so that the later parts of the same feed (AOS-031, AOS-032) need no new stepping stone.
#[cfg(test)]
mod tests;

use super::{Feed, Release};
use crate::{Error, Result};
use serde::Deserialize;

/// More floors than this is a publishing mistake: each one is a step that a device must take.
const FLOORS: usize = 32;
/// The withdrawn versions of a feed; a withdrawal is always followed by a newer target.
const WITHDRAWN: usize = 256;

/// One release that the feed offers, with the rules of a format 1 release.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    version: String,
    system: String,
    sha256: String,
    bytes: u64,
    unpacked_bytes: u64,
    url: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    format: u8,
    arch: String,
    channel: String,
    #[serde(default)]
    profiles: Option<String>,
    /// Required in format 2: without an expiry an old signed feed could hide a withdrawal.
    pub issued_at: u64,
    expires_at: u64,
    target: Entry,
    #[serde(default)]
    floors: Vec<Entry>,
    #[serde(default)]
    withdrawn: Vec<String>,
}

fn refused() -> Error {
    Error::Refused("The signed update feed is not compatible with this preview.")
}

fn is_version(text: &str) -> bool {
    text.len() == 14 && text.bytes().all(|c| c.is_ascii_digit())
}

impl Listing {
    fn release(&self, entry: &Entry) -> Release {
        Release {
            format: 2,
            version: entry.version.clone(),
            arch: self.arch.clone(),
            channel: self.channel.clone(),
            system: entry.system.clone(),
            sha256: entry.sha256.clone(),
            bytes: entry.bytes,
            unpacked_bytes: entry.unpacked_bytes,
            url: entry.url.clone(),
            issued_at: Some(self.issued_at),
            expires_at: Some(self.expires_at),
            profiles: self.profiles.clone(),
        }
    }

    /// Each release must pass the rules of a format 1 release, the floors must rise below the
    /// target, and no offered release may be withdrawn.
    pub fn validate(&self, feed: &Feed, now: u64) -> Result<()> {
        if self.format != 2
            || self.floors.len() > FLOORS
            || self.withdrawn.len() > WITHDRAWN
            || !self.withdrawn.iter().all(|version| is_version(version))
        {
            return Err(refused());
        }
        for entry in self.floors.iter().chain([&self.target]) {
            self.release(entry).validate(feed, now)?;
            if self.withdrawn(&entry.version) {
                return Err(refused());
            }
        }
        let rising = self
            .floors
            .iter()
            .map(|entry| entry.version.as_str())
            .chain([self.target.version.as_str()])
            .collect::<Vec<_>>()
            .windows(2)
            .all(|pair| pair[0] < pair[1]);
        if rising { Ok(()) } else { Err(refused()) }
    }

    pub fn withdrawn(&self, version: &str) -> bool {
        self.withdrawn.iter().any(|withdrawn| withdrawn == version)
    }

    /// The release for a device at `installed`: the lowest floor above it, else the target. A
    /// device that does not know its version takes the lowest floor, the safe step.
    pub fn choose(&self, installed: Option<&str>) -> Release {
        let floor = self
            .floors
            .iter()
            .find(|floor| installed.is_none_or(|version| floor.version.as_str() > version));
        self.release(floor.unwrap_or(&self.target))
    }
}
