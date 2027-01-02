//! Put together what is true now: the drives, the filesystem and its own work.
use std::{thread, time::Duration};

use anima_os_disks::{
    command,
    disks::{self, Disk},
};

use super::super::{
    decision::{Joined, Seen},
    filesystem::{self, Filesystem},
    new_drive::{self, State},
    record::{Change, Operation, Phase},
    start,
};
use super::failure::Gone;
use crate::{Error, Result};

const TRIES: usize = 5;
const PAUSE: Duration = Duration::from_secs(5);

/// The drives and the filesystem, read one directly after the other.
pub struct Now {
    pub disks: Vec<Disk>,
    pub filesystem: Filesystem,
}

impl Now {
    pub fn read() -> Result<Self> {
        command::run("udevadm", &["settle"])?;
        let disks = disks::scan()?;
        let filesystem = Filesystem::read(&disks)?;
        Ok(Self { disks, filesystem })
    }

    /// The new system partition, when its drive is here and has the partitions of this job.
    pub fn new_member(&self, change: &Change) -> Option<&str> {
        let disk = change.target.find(&self.disks)?;
        let part = new_drive::partition(disk, change.layout.system)?;
        Some(&part.path)
    }

    /// The drives of the members that work.
    pub fn working(&self) -> impl Iterator<Item = (&filesystem::Member, &Disk)> {
        self.filesystem.working().filter_map(|member| {
            let path = member.path.as_deref()?;
            let mut disks = self.disks.iter();
            let disk = disks.find(|disk| filesystem::holds(disk, path))?;
            Some((member, disk))
        })
    }

    /// The drive that holds the files: that of the working member that is not the new one.
    pub fn source(&self, change: &Change) -> Result<&Disk> {
        let new = self.new_member(change);
        self.working()
            .find(|(member, _)| member.path.as_deref() != new)
            .map(|(_, disk)| disk)
            .ok_or(Error::Refused(
                "The drive that holds the files cannot be identified.",
            ))
    }

    /// The last write of the filesystem, as the start rule reads it from this drive.
    pub fn generation(&self, source: &Disk) -> Result<u64> {
        let member = self.working().find(|(_, disk)| disk.path == source.path);
        let path = member.and_then(|(member, _)| member.path.as_deref());
        filesystem::generation(path.unwrap_or(&source.path))
    }

    /// Whether the new drive is a member that works.
    pub fn has_new(&self, change: &Change) -> bool {
        self.new_member(change)
            .and_then(|path| self.filesystem.at(path))
            .is_some_and(|member| member.working)
    }

    fn joined(&self, change: &Change) -> Joined {
        let member = self
            .new_member(change)
            .and_then(|path| self.filesystem.at(path));
        match member {
            Some(member) if member.devid == 0 => Joined::Filling,
            Some(member) if member.working => Joined::Member,
            _ => Joined::No,
        }
    }
}

pub fn gone(change: Option<&Change>) -> Gone {
    let Some((change, now)) = change.zip(Now::read().ok()) else {
        return Gone::Unknown;
    };
    if now.source(change).is_err() {
        Gone::First
    } else if change.target.find(&now.disks).is_none() {
        Gone::New
    } else {
        Gone::Unknown
    }
}

/// One answer that fails, for example while a drive resets, does not end a job of many hours.
pub fn seen(operation: &Operation) -> Result<Seen> {
    for _ in 1..TRIES {
        match once(operation) {
            Ok(seen) => return Ok(seen),
            Err(error) => eprintln!("anima-os-storage: {error}"),
        }
        thread::sleep(PAUSE);
    }
    once(operation)
}

fn once(operation: &Operation) -> Result<Seen> {
    let now = Now::read()?;
    if now.filesystem.uuid != operation.filesystem {
        return Err(Error::Refused("This is not the filesystem of the job."));
    }
    let change = operation.change.as_ref();
    let target = change.and_then(|change| {
        let disk = change.target.find(&now.disks)?;
        let state = change.target.state(&change.layout, disk);
        let formatted = operation.phase >= Phase::Joining;
        let used = !new_drive::untouched(change, disk, operation.filesystem, formatted);
        Some(if state == State::Ours && used {
            State::Foreign
        } else {
            state
        })
    });
    Ok(Seen {
        target: target.unwrap_or(State::Absent),
        joined: change.map_or(Joined::No, |change| now.joined(change)),
        members: now.filesystem.expected().count(),
        working: now.filesystem.working().count(),
        balance: filesystem::balance()?,
        replace: filesystem::replace()?,
        mirrored: filesystem::chunks()?.mirrored,
        no_loader_word: start::no_loader_word(),
    })
}
