//! Which drive holds which filesystem of Anima OS.
use anima_os_disks::disks::Disk;

use super::{Recorded, Role, Standing};
use crate::{
    Volume,
    btrfs::{Errors, Members, Space},
    protection::{
        cover::Work,
        start::{self, Start},
    },
};

/// A filesystem that Anima OS uses. `members` is absent when its counters could not be read.
pub struct Filesystem {
    pub uuid: String,
    pub role: Role,
    pub members: Option<Members>,
}

pub struct Place<'a> {
    /// Everything that the kernel lists now.
    pub disks: &'a [Disk],
    pub volumes: &'a [Volume],
    pub filesystems: &'a [Filesystem],
    pub space: Option<Space>,
    pub standing: Standing,
    /// The partitions that the system uses now, or none when that cannot be read.
    pub in_use: Vec<String>,
    /// The members of the mirror when it was last whole.
    pub recorded: Vec<Recorded>,
}

/// A whole physical or virtual drive, not memory, an empty card reader or a boot area.
pub fn is_drive(disk: &Disk) -> bool {
    let name = disk.path.strip_prefix("/dev/").unwrap_or_default();
    disk.kind == "disk"
        && disk.size > 0
        && !["zram", "ram", "nbd", "fd"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
        && !(name.starts_with("mmcblk") && name.contains("boot"))
}

pub fn holds(disk: &Disk, uuid: &str) -> bool {
    disk.uuid.as_deref() == Some(uuid) || disk.children().iter().any(|child| holds(child, uuid))
}

/// The filesystem that the kernel lists at this path, for when Btrfs itself does not answer.
pub fn mounted_at<'a>(disks: &'a [Disk], mount: &str) -> Option<&'a str> {
    disks.iter().find_map(|disk| {
        let mut mounts = disk.mountpoints.iter().flatten().flatten();
        if mounts.any(|path| path == mount) {
            disk.uuid.as_deref()
        } else {
            mounted_at(disk.children(), mount)
        }
    })
}

fn contains(disk: &Disk, path: &str) -> bool {
    disk.path == path || disk.children().iter().any(|child| contains(child, path))
}

impl Place<'_> {
    pub fn role(&self, disk: &Disk) -> Role {
        self.filesystems
            .iter()
            .find(|filesystem| holds(disk, &filesystem.uuid) && !self.left_out(filesystem, disk))
            .map_or(Role::Unused, |filesystem| filesystem.role)
    }

    /// An old copy of the system. Nothing reads or writes it.
    fn left_out(&self, filesystem: &Filesystem, disk: &Disk) -> bool {
        if filesystem.role == Role::System && !self.in_use.is_empty() {
            return !self.in_use.iter().any(|path| contains(disk, path));
        }
        match &self.standing.start {
            Start::Alone(serial) => {
                filesystem.role == Role::System
                    && self.standing.work == Work::None
                    && !start::names(serial, disk)
            }
            _ => false,
        }
    }

    /// The recorded name of the one member of the system that is not connected or not used.
    pub fn name_of_missing(&self, filesystem: &Filesystem) -> Option<&Recorded> {
        let used = |known: &Recorded| {
            self.disks.iter().any(|disk| {
                disk.serial == known.serial
                    && disk.model == known.model
                    && self.role(disk) == Role::System
            })
        };
        let mut gone = self.recorded.iter().filter(|known| !used(known));
        let first = gone.next().filter(|_| filesystem.role == Role::System)?;
        gone.next().is_none().then_some(first)
    }

    /// The errors on every filesystem of the drive, or `None` when one could not be read.
    pub fn errors(&self, disk: &Disk) -> Option<Errors> {
        let mut sum = Errors::default();
        for filesystem in self
            .filesystems
            .iter()
            .filter(|filesystem| holds(disk, &filesystem.uuid))
        {
            let members = filesystem.members.as_ref()?;
            let mut own = members
                .iter()
                .filter(|(path, _)| contains(disk, path))
                .peekable();
            own.peek()?;
            own.for_each(|(_, errors)| sum.add(*errors));
        }
        Some(sum)
    }

    pub fn absent_volumes(&self) -> impl Iterator<Item = &Volume> {
        self.volumes.iter().filter(|volume| {
            let uuid = volume.uuid.to_string();
            !self.disks.iter().any(|disk| holds(disk, &uuid))
        })
    }

    /// Members that a filesystem expects and that no connected drive provides, by filesystem.
    /// A recorded volume with no drive at all is in `absent_volumes` instead.
    pub fn absent_members(&self) -> impl Iterator<Item = (&Filesystem, &str)> {
        let present = |filesystem: &&Filesystem| {
            filesystem.role == Role::System
                || self.disks.iter().any(|disk| holds(disk, &filesystem.uuid))
        };
        self.filesystems
            .iter()
            .filter(present)
            .flat_map(|filesystem| {
                let members = filesystem.members.iter().flat_map(|members| members.keys());
                members
                    .filter(|member| !self.provides(filesystem, member))
                    .map(move |member| (filesystem, member.as_str()))
            })
    }

    /// Btrfs names a member that was absent at the mount `devid:<number>`. A member that went
    /// away later keeps its old path, which another drive can take over.
    fn provides(&self, filesystem: &Filesystem, member: &str) -> bool {
        self.disks.iter().any(|disk| {
            holds(disk, &filesystem.uuid)
                && contains(disk, member)
                && !self.left_out(filesystem, disk)
        })
    }

    /// The members of the system filesystem.
    pub fn system(&self) -> Option<&Members> {
        self.filesystems
            .iter()
            .find(|filesystem| filesystem.role == Role::System)?
            .members
            .as_ref()
    }

    pub fn system_is_incomplete(&self) -> bool {
        self.absent_members()
            .any(|(filesystem, _)| filesystem.role == Role::System)
    }
}
