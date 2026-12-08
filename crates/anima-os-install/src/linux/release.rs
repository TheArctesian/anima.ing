//! Old LVM volume groups and md arrays on a candidate disk: which disks can be
//! released, and how. The live system activates them on boot, so they show as
//! children of the disk even though nothing uses them.
use super::{Result, command, disks::Disk};
use std::collections::HashSet;

/// What the live system found about the stacked layers (LVM, md) on one disk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stacks {
    /// A layer on this disk also lives on another disk.
    shared: bool,
    /// LVM layers exist, but the volume groups could not be read.
    unreadable: bool,
    /// Volume groups that have a physical volume on this disk.
    groups: Vec<String>,
}

impl Stacks {
    /// Take the groups that have a physical volume on this disk.
    fn join_groups(&mut self, groups: &Groups, own_paths: &HashSet<&str>) {
        for (name, members) in groups {
            if members.iter().any(|m| own_paths.contains(m.as_str())) {
                self.groups.push(name.clone());
                self.shared |= members.iter().any(|m| !own_paths.contains(m.as_str()));
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Ready,
    /// The disk can be selected after the operator confirms that its old
    /// volumes are stopped and erased.
    NeedsRelease(&'static str),
    Excluded(&'static str),
}

pub const RELEASE_NOTICE: &str =
    "Old LVM volumes or RAID arrays on this disk will be stopped and erased.";

fn is_array(kind: &str) -> bool {
    kind.starts_with("raid") || kind == "md"
}

fn is_stack(kind: &str) -> bool {
    kind == "lvm" || is_array(kind)
}

/// Layers of the disk, deepest first, so that a layer stops before the one under it.
fn stack_nodes<'a>(node: &'a Disk, nodes: &mut Vec<&'a Disk>) {
    for child in node.children() {
        stack_nodes(child, nodes);
    }
    if is_stack(&node.kind) && !nodes.iter().any(|seen| seen.path == node.path) {
        nodes.push(node);
    }
}

fn paths<'a>(node: &'a Disk, found: &mut HashSet<&'a str>) {
    found.insert(&node.path);
    for child in node.children() {
        paths(child, found);
    }
}

fn foreign_layer(node: &Disk) -> bool {
    (!matches!(node.kind.as_str(), "disk" | "part") && !is_stack(&node.kind))
        || node.children().iter().any(foreign_layer)
}

pub fn verdict(disk: &Disk) -> Verdict {
    let refusal = if disk.kind != "disk" {
        "Not a whole disk."
    } else if disk.ro {
        "Read-only disk."
    } else if disk.rm {
        "Removable disk."
    } else if disk.tran.as_deref() == Some("usb") {
        "Connected by USB. Anima OS is not installed to USB disks."
    } else if disk.size < 32 * 1024 * 1024 * 1024 {
        "Smaller than 32 GiB."
    } else if disk.installer_medium() {
        "This is the installation medium."
    } else if disk.mounted() {
        "A volume on this disk is mounted. Unmount it first."
    } else if foreign_layer(disk) {
        "A volume on this disk is encrypted or in use by another layer."
    } else if disk.stacks.shared {
        "An LVM volume or RAID array on this disk also uses another disk."
    } else if disk.stacks.unreadable {
        "The LVM volumes on this disk cannot be read, so they cannot be stopped safely."
    } else {
        let mut nodes = Vec::new();
        stack_nodes(disk, &mut nodes);
        return if nodes.is_empty() {
            Verdict::Ready
        } else {
            Verdict::NeedsRelease(RELEASE_NOTICE)
        };
    };
    Verdict::Excluded(refusal)
}

/// Fill in the layers that only a look at all disks and at LVM can show.
pub fn annotate(disks: &mut [Disk]) {
    let mut nodes: Vec<Vec<&Disk>> = Vec::new();
    for disk in &*disks {
        let mut own = Vec::new();
        stack_nodes(disk, &mut own);
        nodes.push(own);
    }
    let shared: Vec<bool> = nodes
        .iter()
        .enumerate()
        .map(|(index, own)| {
            own.iter().any(|node| {
                nodes
                    .iter()
                    .enumerate()
                    .any(|(other, list)| other != index && list.iter().any(|n| n.path == node.path))
            })
        })
        .collect();
    let has_volumes = nodes.iter().any(|own| own.iter().any(|n| n.kind == "lvm"));
    let groups = has_volumes.then(volume_groups);
    let mut stacks = Vec::new();
    for (index, disk) in disks.iter().enumerate() {
        let mut own_paths = HashSet::new();
        paths(disk, &mut own_paths);
        let mut found = Stacks {
            shared: shared[index],
            ..Stacks::default()
        };
        if nodes[index].iter().any(|n| n.kind == "lvm") {
            match groups.as_ref().and_then(Option::as_ref) {
                None => found.unreadable = true,
                Some(groups) => found.join_groups(groups, &own_paths),
            }
        }
        stacks.push(found);
    }
    for (disk, found) in disks.iter_mut().zip(stacks) {
        disk.stacks = found;
    }
}

type Groups = Vec<(String, Vec<String>)>;

fn volume_groups() -> Option<Groups> {
    let bytes = command::capture(
        "pvs",
        &[
            "--noheadings",
            "--separator",
            "|",
            "--options",
            "vg_name,pv_name",
        ],
    )
    .ok()?;
    parse_groups(std::str::from_utf8(&bytes).ok()?)
}

fn parse_groups(text: &str) -> Option<Groups> {
    let mut groups: Groups = Vec::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (name, member) = line.trim().split_once('|')?;
        if name.is_empty() {
            continue; // A physical volume that belongs to no group.
        }
        match groups.iter_mut().find(|(known, _)| known == name) {
            Some((_, members)) => members.push(member.to_owned()),
            None => groups.push((name.to_owned(), vec![member.to_owned()])),
        }
    }
    Some(groups)
}

/// Stop the LVM groups and md arrays that live only on `disk`.
/// `verdict` has already refused a disk whose layers reach another disk.
pub fn stop(disk: &Disk) -> Result<()> {
    for name in &disk.stacks.groups {
        command::run("vgchange", &["--activate", "n", name])?;
    }
    let mut nodes = Vec::new();
    stack_nodes(disk, &mut nodes);
    for node in nodes.iter().filter(|node| is_array(&node.kind)) {
        command::run("mdadm", &["--stop", &node.path])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse_groups;

    #[test]
    fn groups_collect_their_physical_volumes() {
        let groups =
            parse_groups("  vg0|/dev/sda2\n  vg0|/dev/sdb1\n  |/dev/sdc1\n  vg1|/dev/md0\n")
                .expect("valid listing");
        assert_eq!(
            groups,
            vec![
                ("vg0".into(), vec!["/dev/sda2".into(), "/dev/sdb1".into()]),
                ("vg1".into(), vec!["/dev/md0".into()]),
            ]
        );
    }

    #[test]
    fn malformed_listing_is_unreadable() {
        assert!(parse_groups("no separator here").is_none());
    }
}
