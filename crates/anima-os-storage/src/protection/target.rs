//! The one drive that a person confirmed for erasure, and how to know it again.
//!
//! Every erase asks [`Target::state`] first, with a list that was read while the drive was held.
use anima_os_disks::disks::Disk;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    const TABLE: Uuid = Uuid::from_u128(1);
    const BOOT: Uuid = Uuid::from_u128(2);
    const SYSTEM: Uuid = Uuid::from_u128(3);

    fn layout() -> Layout {
        Layout {
            table: TABLE,
            boot: BOOT,
            system: SYSTEM,
            system_mib: 100,
        }
    }

    fn old() -> Value {
        json!({"path":"/dev/vdb","type":"disk","size":1000,"model":"M","serial":"S","wwn":"w",
            "ptuuid":"old","children":[
            {"path":"/dev/vdb1","type":"part","partn":1,"partuuid":"p1","size":10,"fstype":"ntfs","uuid":"u1"},
            {"path":"/dev/vdb2","type":"part","partn":2,"partuuid":"p2","size":20,"fstype":"ext4","uuid":"u2"}]})
    }

    fn disk(value: Value) -> Disk {
        serde_json::from_value(value).expect("a disk")
    }

    fn state(change: impl Fn(&mut Value)) -> State {
        let target = Target::of(&disk(old())).expect("a target");
        let mut now = old();
        change(&mut now);
        target.state(&layout(), &disk(now))
    }

    #[test]
    fn a_drive_is_the_confirmed_one_only_with_every_part_of_its_identity() {
        assert_eq!(state(|_| {}), State::Before);
        for (key, other) in [
            ("serial", json!("T")),
            ("serial", json!(null)),
            ("model", json!("N")),
            ("wwn", json!("x")),
            ("size", json!(999)),
        ] {
            assert_eq!(
                state(|now| now[key] = other.clone()),
                State::Absent,
                "{key}"
            );
        }
    }

    #[test]
    fn what_a_cut_erase_leaves_is_still_the_confirmed_drive() {
        let wiped = |part: &mut Value| {
            part["fstype"] = json!(null);
            part["uuid"] = json!(null);
        };
        assert_eq!(state(|now| wiped(&mut now["children"][0])), State::Before);
        assert_eq!(state(|now| now["children"] = json!([])), State::Before);
        let blank = |now: &mut Value| {
            now["children"] = json!([]);
            now["ptuuid"] = json!(null);
        };
        assert_eq!(state(blank), State::Before);
        let begun = |now: &mut Value| {
            now["children"] = json!([]);
            now["ptuuid"] = json!(TABLE);
        };
        assert_eq!(state(begun), State::Before);
    }

    #[test]
    fn a_drive_that_somebody_used_in_the_meantime_is_not_written_to() {
        assert_eq!(
            state(|now| now["children"][1]["uuid"] = json!("new")),
            State::Foreign
        );
        assert_eq!(
            state(|now| now["children"][1]["size"] = json!(21)),
            State::Foreign
        );
        assert_eq!(state(|now| now["ptuuid"] = json!("other")), State::Foreign);
        let whole = |now: &mut Value| {
            now["children"] = json!([]);
            now["ptuuid"] = json!(null);
            now["fstype"] = json!("ext4");
        };
        assert_eq!(state(whole), State::Foreign);
    }

    #[test]
    fn the_new_partitions_are_known_by_the_identities_chosen_before() {
        let ours = |now: &mut Value| {
            now["ptuuid"] = json!(TABLE);
            now["children"][0]["partuuid"] = json!(BOOT);
            now["children"][1]["partuuid"] = json!(SYSTEM);
        };
        assert_eq!(state(ours), State::Ours);
        let script = layout().script();
        for id in [TABLE, BOOT, SYSTEM] {
            assert!(script.contains(&id.to_string()));
        }
        let mut now = old();
        ours(&mut now);
        let now = disk(now);
        assert_eq!(
            partition(&now, SYSTEM).expect("a partition").path,
            "/dev/vdb2"
        );
        assert!(partition(&now, TABLE).is_none());
    }

    #[test]
    fn two_drives_that_answer_alike_are_not_told_apart() {
        let disks = [disk(old()), disk(old())];
        let target = Target::of(&disks[0]).expect("a target");
        assert!(target.find(&disks[..1]).is_some());
        assert!(target.find(&disks).is_none());
        let mut nameless = old();
        nameless["serial"] = json!(" ");
        assert!(Target::of(&disk(nameless)).is_none());
    }
}
