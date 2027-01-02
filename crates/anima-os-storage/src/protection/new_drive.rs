//! The one drive that a person confirmed for erasure, and how to know it again.
//!
//! Every erase asks [`Target::state`] first, with a list that was read while the drive was held.
#[cfg(test)]
mod tests;

use anima_os_disks::disks::Disk;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::record::Change;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Target {
    pub model: Option<String>,
    pub serial: String,
    wwn: Option<String>,
    pub bytes: u64,
    table: Table,
}

/// The partitions of a drive and what each one held when the person saw the plan.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct Table {
    id: Option<String>,
    held: Held,
    parts: Vec<Part>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct Part {
    number: Option<u32>,
    id: Option<String>,
    kind: Option<String>,
    bytes: u64,
    held: Held,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
struct Held {
    kind: Option<String>,
    uuid: Option<String>,
    label: Option<String>,
}

/// The identities of the new partitions, chosen before the first write.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Layout {
    pub table: Uuid,
    pub boot: Uuid,
    pub system: Uuid,
    pub system_mib: u64,
}

/// What is on the confirmed drive now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The drive is not connected.
    Absent,
    /// What the person saw, or what an erase that was cut off left of it.
    Before,
    /// The partitions that this job made.
    Ours,
    /// Something else. Somebody used the drive in the meantime, so it must not be written to.
    Foreign,
}

fn known(text: Option<&String>) -> Option<String> {
    text.filter(|text| !text.trim().is_empty()).cloned()
}

impl Held {
    fn of(node: &Disk) -> Self {
        Self {
            kind: known(node.fstype.as_ref()),
            uuid: known(node.uuid.as_ref()),
            label: known(node.label.as_ref()),
        }
    }

    /// The same content, or nothing any more.
    fn left_of(&self, before: &Self) -> bool {
        self == before || *self == Self::default()
    }
}

impl Table {
    fn of(disk: &Disk) -> Self {
        Self {
            id: known(disk.ptuuid.as_ref()),
            held: Held::of(disk),
            parts: disk
                .children()
                .iter()
                .map(|part| Part {
                    number: part.partn,
                    id: known(part.partuuid.as_ref()),
                    kind: known(part.parttype.as_ref()),
                    bytes: part.size,
                    held: Held::of(part),
                })
                .collect(),
        }
    }

    /// The same table with each content untouched or gone, or no table any more. The second copy
    /// of a table at the end of the drive can outlive the first one.
    fn left_of(&self, before: &Self) -> bool {
        let gone = self.parts.is_empty() && (self.id.is_none() || self.id == before.id);
        let same = self.id == before.id
            && self.parts.len() == before.parts.len()
            && self.parts.iter().zip(&before.parts).all(|(now, old)| {
                (now.number, &now.id, &now.kind, now.bytes)
                    == (old.number, &old.id, &old.kind, old.bytes)
                    && now.held.left_of(&old.held)
            });
        (gone || same) && self.held.left_of(&before.held)
    }
}

/// The serial number that the drive reports, or `None` when it reports none.
pub fn serial(disk: &Disk) -> Option<&str> {
    disk.serial
        .as_deref()
        .map(str::trim)
        .filter(|serial| !serial.is_empty())
}

impl Target {
    /// `None` for a drive that cannot be known again, because it reports no serial number.
    pub fn of(disk: &Disk) -> Option<Self> {
        Some(Self {
            model: disk.model.clone(),
            serial: serial(disk)?.to_owned(),
            wwn: known(disk.wwn.as_ref()),
            bytes: disk.size,
            table: Table::of(disk),
        })
    }

    fn is(&self, disk: &Disk) -> bool {
        serial(disk) == Some(self.serial.as_str())
            && disk.model == self.model
            && known(disk.wwn.as_ref()) == self.wwn
            && disk.size == self.bytes
            && disk.kind == "disk"
    }

    /// The drive in this list. Two that answer alike are as good as none.
    pub fn find<'a>(&self, disks: &'a [Disk]) -> Option<&'a Disk> {
        let mut same = disks.iter().filter(|disk| self.is(disk));
        same.next().filter(|_| same.next().is_none())
    }

    pub fn state(&self, layout: &Layout, disk: &Disk) -> State {
        if !self.is(disk) {
            return State::Absent;
        }
        let now = Table::of(disk);
        if layout.made(&now) {
            State::Ours
        } else if now.left_of(&self.table) || layout.begun(&now) {
            State::Before
        } else {
            State::Foreign
        }
    }
}

impl Layout {
    fn made(&self, table: &Table) -> bool {
        let id = |id: &Option<String>, wanted: Uuid| {
            id.as_deref().and_then(|id| Uuid::parse_str(id).ok()) == Some(wanted)
        };
        let [boot, system] = table.parts.as_slice() else {
            return false;
        };
        id(&table.id, self.table) && id(&boot.id, self.boot) && id(&system.id, self.system)
    }

    /// The new table was being written when the power went.
    fn begun(&self, table: &Table) -> bool {
        table.parts.is_empty()
            && table.held == Held::default()
            && table.id.as_deref().and_then(|id| Uuid::parse_str(id).ok()) == Some(self.table)
    }

    /// The new table, as `sfdisk` reads it. It gives each partition the identity chosen before.
    pub fn script(&self) -> String {
        format!(
            "label: gpt\nlabel-id: {}\n\
             start=1MiB, size=1024MiB, type=C12A7328-F81F-11D2-BA4B-00A0C93EC93B, uuid={}, name=\"ESP\"\n\
             start=1025MiB, size={}MiB, type=0FC63DAF-8483-4772-8E79-3D69D8477DE4, uuid={}, name=\"Anima\"\n",
            self.table, self.boot, self.system_mib, self.system
        )
    }
}

/// The new partitions still hold only what the job put there: in the system partition nothing or a
/// part of this filesystem, and in the boot partition its own files. Only then may the drive be
/// written to again without a new plan. Before `formatted`, the boot partition can be empty.
pub fn untouched(change: &Change, disk: &Disk, filesystem: Uuid, formatted: bool) -> bool {
    let boot = partition(disk, change.layout.boot).map(Held::of);
    let system = partition(disk, change.layout.system).map(Held::of);
    let (Some(boot), Some(system)) = (boot, system) else {
        return false;
    };
    let ours = system.kind.as_deref() == Some("btrfs")
        && system.uuid.and_then(|id| Uuid::parse_str(&id).ok()) == Some(filesystem);
    let labeled =
        boot.kind.as_deref() == Some("vfat") && boot.label.as_ref() == Some(&change.boot_label);
    let begun = !formatted
        && match boot.kind.as_deref() {
            None => true,
            Some(kind) => kind == "vfat" && boot.label.is_none(),
        };
    (labeled || begun) && (ours || system.kind.is_none())
}

/// The partition with this identity.
pub fn partition(disk: &Disk, id: Uuid) -> Option<&Disk> {
    disk.children().iter().find(|part| {
        part.kind == "part"
            && part
                .partuuid
                .as_deref()
                .and_then(|id| Uuid::parse_str(id).ok())
                == Some(id)
    })
}
