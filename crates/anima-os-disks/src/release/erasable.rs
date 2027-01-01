//! Whether one drive may be erased beside a running system. An old copy of that system shares the
//! identity of its filesystem, so the ordinary rules take it for a part of the running one.
use super::{Disk, Verdict, annotate, paths};
use crate::{command, unfinished};
use std::{
    collections::{BTreeMap, HashSet},
    time::Duration,
};
use uuid::Uuid;

/// The filesystem of the running system, and the partitions that it uses now. One that is being
/// filled counts too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub filesystem: Uuid,
    pub in_use: Vec<String>,
}

/// How many drives each Btrfs filesystem on one disk was made of, by the path that holds it. One
/// that could not be read is absent.
pub type Expected = BTreeMap<String, u64>;

const READ_LIMIT: Duration = Duration::from_secs(30);

fn is_btrfs(node: &Disk) -> bool {
    node.fstype.as_deref() == Some("btrfs")
}

/// Read it from the superblocks. Only connected members of a pool link drives, so nothing else
/// tells of a partner that is not here.
#[must_use]
pub fn expected(disk: &Disk) -> Expected {
    let mut found = Expected::new();
    for child in disk.children() {
        found.extend(expected(child));
    }
    if is_btrfs(disk)
        && let Ok((0, bytes)) = command::observe(
            "btrfs",
            &["inspect-internal", "dump-super", &disk.path],
            READ_LIMIT,
        )
        && let Some(count) = count_of_members(&String::from_utf8_lossy(&bytes))
    {
        found.insert(disk.path.clone(), count);
    }
    found
}

fn count_of_members(text: &str) -> Option<u64> {
    text.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        (words.next() == Some("num_devices")).then(|| words.next()?.parse().ok())?
    })
}

/// A Btrfs filesystem on the disk has, or can have, a part on another one.
#[must_use]
pub fn shares_a_pool(disk: &Disk, expected: &Expected) -> bool {
    (is_btrfs(disk) && expected.get(&disk.path) != Some(&1))
        || disk
            .children()
            .iter()
            .any(|child| shares_a_pool(child, expected))
}

impl Running {
    fn is_copy(&self, node: &Disk) -> bool {
        is_btrfs(node)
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
pub(crate) fn free(disk: &Disk, disks: &[Disk], running: &Running, expected: &Expected) -> bool {
    beside_old_copy(disk, disks, running)
        .or_else(|| judged(disk.clone(), disks))
        .is_some_and(|disk| {
            disk.linked.is_empty()
                && !in_a_set(&disk)
                && !shares_a_pool(&disk, expected)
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
    use super::{Disk, Expected, Running, count_of_members, free};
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
        // To a system with another filesystem, the same drive is never free.
        let other = Running {
            filesystem: uuid::Uuid::nil(),
            ..running.clone()
        };
        let expected = Expected::from([("/dev/vdb2".into(), 2), ("/dev/vdb3".into(), 1)]);
        assert!(!free(&disks[1], &disks, &other, &expected));
        free(&disks[1], &disks, &running, &expected)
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
        let running = Running {
            filesystem: SYSTEM.parse().expect("a UUID"),
            in_use: vec!["/dev/vda2".into()],
        };
        let none = Expected::new();
        assert!(free(&blank, std::slice::from_ref(&blank), &running, &none));
    }

    #[test]
    fn a_pool_whose_other_drives_are_absent_is_not_free() {
        let other = "22222222-2222-4222-8222-222222222222";
        let pool = json!({"path": "/dev/vdb", "type": "disk", "size": 40_u64 << 30,
            "fstype": "btrfs", "uuid": other});
        let disks: Vec<Disk> =
            serde_json::from_value(json!([installed("/dev/vda", Some("/persist")), pool]))
                .expect("the drives");
        let running = Running {
            filesystem: SYSTEM.parse().expect("a UUID"),
            in_use: vec!["/dev/vda2".into()],
        };
        let is_free = |expected: &Expected| free(&disks[1], &disks, &running, expected);
        assert!(is_free(&Expected::from([("/dev/vdb".into(), 1)])));
        assert!(!is_free(&Expected::from([("/dev/vdb".into(), 2)])));
        assert!(!is_free(&Expected::new()), "the superblock was not read");
    }

    #[test]
    fn the_superblock_says_how_many_drives_there_are() {
        let text = "superblock: bytenr=65536, device=/dev/vdb\nbytes_used\t\t147456\nsectorsize\t\t4096\nnum_devices\t\t2\ndev_item.devid\t\t1\n";
        assert_eq!(count_of_members(text), Some(2));
        for damaged in ["", "num_devices", "num_devices\t\tx"] {
            assert_eq!(count_of_members(damaged), None);
        }
    }
}
