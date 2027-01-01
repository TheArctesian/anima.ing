//! Whether one drive may be erased beside a running system. An old copy of that system shares the
//! identity of its filesystem, so the ordinary rules take it for a part of the running one.
use super::{Disk, Verdict, annotate, paths};
use crate::unfinished;
use std::collections::HashSet;
use uuid::Uuid;

/// The filesystem of the running system, and the partitions that it uses now. One that is being
/// filled counts too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub filesystem: Uuid,
    pub in_use: Vec<String>,
}

impl Running {
    fn is_copy(&self, node: &Disk) -> bool {
        node.fstype.as_deref() == Some("btrfs")
            && node.uuid.as_deref().and_then(|id| Uuid::parse_str(id).ok()) == Some(self.filesystem)
    }

    fn copies(&self, node: &Disk) -> usize {
        let below: usize = node.children().iter().map(|child| self.copies(child)).sum();
        below + usize::from(self.is_copy(node))
    }

    fn uses(&self, disk: &Disk) -> bool {
        let mut own = HashSet::new();
        paths(disk, &mut own);
        self.in_use.iter().any(|path| own.contains(path.as_str()))
    }

    /// The place of the one partition with a copy that nothing uses.
    fn unused_copy(&self, disk: &Disk) -> Option<usize> {
        if self.in_use.is_empty() || self.uses(disk) || self.copies(disk) != 1 {
            return None;
        }
        disk.children().iter().position(|part| {
            self.is_copy(part)
                && part.kind == "part"
                && part.children().is_empty()
                && !part.mounted()
        })
    }
}

/// The disk as if the partition with its old copy were empty, judged again. Every other rule still
/// counts for the rest of it. `None` when it has no old copy, or when the running system or a
/// third drive can have a part in that copy.
#[must_use]
pub fn beside_old_copy(disk: &Disk, disks: &[Disk], running: &Running) -> Option<Disk> {
    let part = running.unused_copy(disk)?;
    let elsewhere = disks
        .iter()
        .filter(|other| other.path != disk.path && running.copies(other) > 0)
        .all(|other| running.uses(other));
    if !elsewhere {
        return None;
    }
    let mut without = disk.clone();
    without.children[part].fstype = None;
    without.children[part].uuid = None;
    judged(without, disks)
}

/// What the whole list says about this disk, read again from its signatures.
fn judged(disk: Disk, disks: &[Disk]) -> Option<Disk> {
    let path = disk.path.clone();
    let others = disks.iter().filter(|other| other.path != path).cloned();
    let mut list: Vec<_> = std::iter::once(disk).chain(others).collect();
    for disk in &mut list {
        disk.linked.clear();
    }
    annotate(&mut list);
    list.into_iter().next()
}

/// The last look before an erase: nothing uses the disk and no other disk needs it.
pub(crate) fn free(disk: &Disk, disks: &[Disk], running: Option<&Running>) -> bool {
    running
        .and_then(|running| beside_old_copy(disk, disks, running))
        .or_else(|| judged(disk.clone(), disks))
        .is_some_and(|disk| {
            disk.linked.is_empty()
                && !in_a_set(&disk)
                && match disk.verdict() {
                    Verdict::Ready => true,
                    Verdict::NeedsRelease(_) => unfinished::detected(&disk),
                    Verdict::Excluded(_) => false,
                }
        })
}

/// Erasing one drive of a set can destroy files on the others.
#[must_use]
pub fn in_a_set(disk: &Disk) -> bool {
    !matches!(disk.kind.as_str(), "disk" | "part")
        || matches!(
            disk.fstype.as_deref(),
            Some("LVM2_member" | "linux_raid_member" | "zfs_member" | "bcache" | "drbd")
        )
        || disk.children().iter().any(in_a_set)
}

#[cfg(test)]
mod tests {
    use super::{Disk, Running, free};
    use serde_json::{Value, json};

    const SYSTEM: &str = "11111111-1111-4111-8111-111111111111";

    fn installed(path: &str, mount: Option<&str>) -> Value {
        json!({"path": path, "type": "disk", "size": 40_u64 << 30, "serial": path, "children": [
            {"path": format!("{path}1"), "type": "part", "fstype": "vfat", "label": "ANIMA_EFI"},
            {"path": format!("{path}2"), "type": "part", "fstype": "btrfs", "label": "ANIMA_OS",
                "uuid": SYSTEM, "mountpoints": [mount]}]})
    }

    fn pair() -> Vec<Value> {
        vec![
            installed("/dev/vda", Some("/persist")),
            installed("/dev/vdb", None),
        ]
    }

    /// The second drive, with the first one and what else is in use.
    fn second_is_free(disks: Vec<Value>, in_use: &[&str]) -> bool {
        let disks: Vec<Disk> = serde_json::from_value(disks.into()).expect("the drives");
        let running = Running {
            filesystem: SYSTEM.parse().expect("a UUID"),
            in_use: in_use.iter().map(|&path| path.to_owned()).collect(),
        };
        // Without the running system to compare with, the same drive is never free.
        assert!(!free(&disks[1], &disks, None));
        free(&disks[1], &disks, Some(&running))
    }

    #[test]
    fn only_a_copy_that_the_running_system_does_not_use_is_free() {
        assert!(second_is_free(pair(), &["/dev/vda2"]));
        assert!(!second_is_free(pair(), &["/dev/vda2", "/dev/vdb2"]));
        assert!(!second_is_free(pair(), &[]));
        let mut mounted = pair();
        mounted[1] = installed("/dev/vdb", Some("/mnt"));
        assert!(!second_is_free(mounted, &["/dev/vda2"]));
    }

    #[test]
    fn a_third_drive_with_the_same_filesystem_keeps_the_copy() {
        let mut three = pair();
        three.push(installed("/dev/vdc", None));
        assert!(!second_is_free(three.clone(), &["/dev/vda2"]));
        assert!(second_is_free(three, &["/dev/vda2", "/dev/vdc2"]));
    }

    #[test]
    fn another_layer_on_the_drive_keeps_the_copy() {
        for kind in ["lvm", "raid1", "crypt"] {
            let mut disks = pair();
            disks[1]["children"][1]["children"] = json!([{"path": "/dev/mapper/x", "type": kind}]);
            assert!(!second_is_free(disks, &["/dev/vda2"]), "{kind}");
        }
        let other = "22222222-2222-4222-8222-222222222222";
        for kind in ["LVM2_member", "linux_raid_member", "zfs_member"] {
            let mut disks = pair();
            let part = json!({"path": "/dev/vdb3", "type": "part", "fstype": kind, "uuid": other});
            disks[1]["children"]
                .as_array_mut()
                .expect("parts")
                .push(part);
            assert!(!second_is_free(disks, &["/dev/vda2"]), "{kind}");
        }
        let mut pool = pair();
        let part = json!({"path": "/dev/vdb3", "type": "part", "fstype": "btrfs", "uuid": other});
        pool[1]["children"]
            .as_array_mut()
            .expect("parts")
            .push(part);
        pool.push(
            json!({"path": "/dev/vdc", "type": "disk", "size": 40_u64 << 30,
            "fstype": "btrfs", "uuid": other}),
        );
        assert!(!second_is_free(pool, &["/dev/vda2"]));
    }

    #[test]
    fn what_an_erase_that_was_cut_off_left_is_free() {
        let mut disks = pair();
        disks[1]["children"][1]["label"] = Value::Null;
        assert!(second_is_free(disks, &["/dev/vda2"]));
        let blank = json!({"path": "/dev/vdb", "type": "disk", "size": 40_u64 << 30});
        let blank: Disk = serde_json::from_value(blank).expect("a blank drive");
        assert!(free(&blank, std::slice::from_ref(&blank), None));
    }
}
