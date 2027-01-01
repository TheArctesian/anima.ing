//! The members of the system filesystem as the kernel uses them now.
use std::{fs, path::PathBuf, time::Duration};

use anima_os_disks::{disks::Disk, release::erasable::Running};
use uuid::Uuid;

use super::reports::{self, Balance, Chunks, Listed, Replace};
use crate::{Error, PERSIST, Result, btrfs};

const LIMIT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub devid: u64,
    pub bytes: u64,
    pub path: Option<String>,
    /// Connected, opened by the filesystem and written to. An old copy that came back has a path
    /// and is still not used.
    pub working: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filesystem {
    pub uuid: Uuid,
    pub members: Vec<Member>,
}

impl Filesystem {
    pub fn read(disks: &[Disk]) -> Result<Self> {
        Self::read_within(disks, LIMIT)
    }

    pub fn read_within(disks: &[Disk], limit: Duration) -> Result<Self> {
        let text = btrfs::report(
            &["filesystem", "show", "--raw", "--mounted", PERSIST],
            limit,
        )?;
        let (uuid, listed) = reports::listing(&text).ok_or(UNREADABLE)?;
        let members = listed
            .into_iter()
            .map(|member| {
                let used = used(uuid, member.devid);
                Member::of(member, disks, used)
            })
            .collect();
        Ok(Self { uuid, members })
    }

    /// The members without the target of a replace, which has the number 0.
    pub fn expected(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|member| member.devid != 0)
    }

    pub fn working(&self) -> impl Iterator<Item = &Member> {
        self.expected().filter(|member| member.working)
    }

    pub fn missing(&self) -> impl Iterator<Item = &Member> {
        self.expected().filter(|member| !member.working)
    }

    /// The member at this path. One that was lost keeps its old path, and the new member can have
    /// the same one.
    pub fn at(&self, path: &str) -> Option<&Member> {
        self.members
            .iter()
            .filter(|member| member.path.as_deref() == Some(path))
            .min_by_key(|member| (member.devid != 0, !member.working))
    }

    /// What no erase may touch: the partitions that work, and the one that a replace fills.
    pub fn running(&self) -> Running {
        Running {
            filesystem: self.uuid,
            in_use: self
                .members
                .iter()
                .filter(|member| member.working || member.devid == 0)
                .filter_map(|member| member.path.clone())
                .collect(),
        }
    }
}

impl Member {
    fn of(listed: Listed, disks: &[Disk], used: bool) -> Self {
        let there = listed
            .path
            .as_deref()
            .is_some_and(|path| disks.iter().any(|disk| holds(disk, path)));
        Self {
            devid: listed.devid,
            bytes: listed.bytes,
            path: listed.path,
            working: there && used,
        }
    }
}

/// Whether the kernel uses this member, from what Btrfs documents in `/sys/fs/btrfs`.
pub fn used(uuid: Uuid, devid: u64) -> bool {
    let folder = PathBuf::from(format!("/sys/fs/btrfs/{uuid}/devinfo/{devid}"));
    let says = |name: &str, value: &str| {
        fs::read_to_string(folder.join(name)).is_ok_and(|text| text.trim() == value)
    };
    says("missing", "0") && says("writeable", "1")
}

const UNREADABLE: Error = Error::Refused("The members of the system filesystem cannot be read.");

/// The disk has a partition or another layer with this path.
pub fn holds(disk: &Disk, path: &str) -> bool {
    disk.path == path || disk.children().iter().any(|child| holds(child, path))
}

pub fn chunks() -> Result<Chunks> {
    let text = btrfs::report(&["filesystem", "usage", "-b", PERSIST], LIMIT)?;
    reports::chunks(&text).ok_or(UNREADABLE)
}

pub fn balance() -> Result<Balance> {
    let (_, text) = btrfs::answer(&["balance", "status", PERSIST], LIMIT)?;
    reports::balance(&text).ok_or(Error::Refused("The state of the balance cannot be read."))
}

pub fn replace() -> Result<Replace> {
    let text = btrfs::report(&["replace", "status", "-1", PERSIST], LIMIT)?;
    reports::replace(&text).ok_or(Error::Refused("The state of the replace cannot be read."))
}

/// The number of the last write in the superblock of a member.
pub fn generation(path: &str) -> Result<u64> {
    let text = btrfs::report(&["inspect-internal", "dump-super", path], LIMIT)?;
    reports::generation(&text).ok_or(UNREADABLE)
}

pub fn scrub_progress() -> Option<u8> {
    let (_, text) = btrfs::answer(&["scrub", "status", PERSIST], LIMIT).ok()?;
    reports::scrub_progress(&text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_old_copy_that_came_back_has_a_path_and_does_not_work() {
        let disk: Disk =
            serde_json::from_value(json!({"path":"/dev/vdb","type":"disk","children":[
            {"path":"/dev/vdb2","type":"part"}]}))
            .expect("a disk");
        let listed = |path: Option<&str>| Listed {
            devid: 2,
            bytes: 10,
            path: path.map(str::to_owned),
        };
        let here = listed(Some("/dev/vdb2"));
        assert!(Member::of(here.clone(), std::slice::from_ref(&disk), true).working);
        assert!(!Member::of(here.clone(), std::slice::from_ref(&disk), false).working);
        assert!(!Member::of(here, &[], true).working);
        assert!(!Member::of(listed(None), &[disk], true).working);
    }

    #[test]
    fn a_new_member_is_found_at_the_path_that_the_lost_one_had() {
        let member = |devid, working| Member {
            devid,
            bytes: 10,
            path: Some("/dev/vdb2".into()),
            working,
        };
        for new in [member(0, false), member(3, true)] {
            let filesystem = Filesystem {
                uuid: Uuid::nil(),
                members: vec![member(2, false), new.clone()],
            };
            assert_eq!(filesystem.at("/dev/vdb2"), Some(&new));
            assert_eq!(filesystem.running().in_use, ["/dev/vdb2"]);
        }
    }
}
