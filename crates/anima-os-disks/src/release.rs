//! Old LVM volume groups and md arrays on a candidate disk: which disks can be
//! released, and how. The live system activates them on boot, so they show as
//! children of the disk even though nothing uses them.
mod crypto;
pub mod erasable;
mod layout;
mod lvm;
mod mounts;
mod pools;
mod raid;
mod spaces;
mod swap;
use crate::{Error, Result, command, disks::Disk, unfinished};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Reset {
    Interrupted,
    Zfs,
    Orphan,
    Raid,
    Encrypted,
}

/// What the live system found about the stacked layers (LVM, md) on one disk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stacks {
    blocked: bool,
    reset: HashSet<Reset>,
    unmount: bool,
    unreadable: bool,
    groups: Vec<String>,
    layers: HashSet<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Ready,
    /// The disk can be selected after the operator confirms that its old
    /// volumes are stopped and erased.
    NeedsRelease(&'static str),
    Excluded(&'static str),
}

/// The most disks that one linked set may hold: a system disk and its data volumes.
pub const MAX_MEMBERS: usize = 17;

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

fn foreign_layer(node: &Disk, encrypted: bool) -> bool {
    !(matches!(node.kind.as_str(), "disk" | "part")
        || is_stack(&node.kind)
        || encrypted && node.kind == "crypt")
        || node
            .children()
            .iter()
            .any(|child| foreign_layer(child, encrypted))
}

pub(crate) fn verdict(disk: &Disk) -> Verdict {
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
    } else if spaces::detected(disk) {
        "Windows Storage Spaces member. Manage this pool in Windows before reusing the drive."
    } else if raid::intel(disk) {
        "Intel RST member. Back up the array and remove the drive using Intel storage management before rescanning."
    } else if let Some(problem) = disk.health.failure {
        problem
    } else if disk.mounted() && !disk.stacks.unmount {
        "A volume is mounted outside a safe media folder or is in use. Close it and rescan."
    } else if foreign_layer(disk, disk.stacks.reset.contains(&Reset::Encrypted)) {
        "A volume on this disk is encrypted or in use by another layer."
    } else if disk.stacks.blocked {
        "Storage membership could not be verified. Reconnect missing drives and rescan."
    } else if disk.stacks.unreadable {
        "The LVM volumes on this disk cannot be read, so they cannot be stopped safely."
    } else {
        return release_notice(disk);
    };
    Verdict::Excluded(refusal)
}

fn release_notice(disk: &Disk) -> Verdict {
    if !disk.linked.is_empty() {
        Verdict::NeedsRelease("All linked drives must be erased together.")
    } else if disk.stacks.reset.contains(&Reset::Interrupted) {
        Verdict::NeedsRelease(
            "Possible interrupted installation. Starting over erases all data on this drive.",
        )
    } else if disk.stacks.reset.contains(&Reset::Zfs) {
        Verdict::NeedsRelease(
            "Installation will erase this ZFS member. Other members of its pool may lose data.",
        )
    } else if swap::active(disk) {
        Verdict::NeedsRelease("Installation will stop swap on this disk and erase all its data.")
    } else if disk.stacks.unmount {
        Verdict::NeedsRelease("Installation will unmount the selected volumes and erase all data.")
    } else if disk.stacks.reset.contains(&Reset::Encrypted) {
        Verdict::NeedsRelease(
            "Installation will erase the encrypted volume and all data without unlocking it.",
        )
    } else if disk.stacks.reset.contains(&Reset::Raid) {
        Verdict::NeedsRelease(
            "Installation will erase RAID metadata and all data. Missing members cannot be recovered here.",
        )
    } else if disk.stacks.reset.contains(&Reset::Orphan) {
        Verdict::NeedsRelease("Installation will erase old LVM metadata and all data.")
    } else if !disk.stacks.groups.is_empty() {
        Verdict::NeedsRelease(RELEASE_NOTICE)
    } else {
        let mut nodes = Vec::new();
        stack_nodes(disk, &mut nodes);
        if nodes.is_empty() {
            Verdict::Ready
        } else {
            Verdict::NeedsRelease(RELEASE_NOTICE)
        }
    }
}

fn inspect(disk: &Disk, groups: &lvm::Inventory, known: &HashSet<&str>) -> Stacks {
    let mut nodes = Vec::new();
    stack_nodes(disk, &mut nodes);
    let mut found = Stacks {
        layers: nodes.iter().map(|n| n.path.clone()).collect(),
        ..Stacks::default()
    };
    if unfinished::detected(disk) {
        found.reset.insert(Reset::Interrupted);
    }
    groups.inspect(disk, known, &mut found);
    pools::inspect(disk, &mut found);
    raid::inspect(disk, &mut found);
    crypto::inspect(disk, &mut found);
    mounts::inspect(disk, &mut found);
    found
}

fn connected(left: &Stacks, right: &Stacks) -> bool {
    !left.layers.is_disjoint(&right.layers)
        || left.groups.iter().any(|id| right.groups.contains(id))
}

// A disk can connect several otherwise independent groups. Every disk in
// that component must pass its own eligibility checks before any is offered.
fn link(disks: &mut [Disk]) {
    let mut remaining: Vec<_> = (0..disks.len()).collect();
    while let Some(first) = remaining.pop() {
        let mut members = vec![first];
        let mut at = 0;
        while at < members.len() {
            let here = &disks[members[at]].stacks;
            remaining.retain(|&i| {
                let joins = connected(here, &disks[i].stacks);
                if joins {
                    members.push(i);
                }
                !joins
            });
            at += 1;
        }
        if members.len() < 2 {
            continue;
        }
        let blocked = members.len() > MAX_MEMBERS || members.iter().any(|&i| !disks[i].allowed());
        let mut names: Vec<_> = members.iter().map(|&i| disks[i].path.clone()).collect();
        names.sort();
        for i in members {
            disks[i].stacks.blocked |= blocked;
            disks[i].linked.clone_from(&names);
        }
    }
}

/// Find what else each disk of the whole list belongs to.
pub fn annotate(disks: &mut [Disk]) {
    let groups = lvm::inventory(disks);
    let mut known = HashSet::new();
    for disk in disks.iter() {
        paths(disk, &mut known);
    }
    let stacks: Vec<_> = disks
        .iter()
        .map(|disk| inspect(disk, &groups, &known))
        .collect();
    for (disk, found) in disks.iter_mut().zip(stacks) {
        disk.stacks = found;
    }
    link(disks);
}

pub(crate) fn authorize<'a>(
    current: &[&Disk],
    reviewed: impl Iterator<Item = &'a Disk>,
) -> Result<()> {
    let mut reviewed = reviewed;
    for live in current {
        let chosen = reviewed
            .next()
            .ok_or(Error::Refused("Missing reviewed drive."))?;
        if !layout::unchanged(live, chosen)
            || live.linked != chosen.linked
            || live
                .linked
                .iter()
                .any(|path| !current.iter().any(|d| &d.path == path))
        {
            return Err(Error::Refused(
                "Linked drives changed or were not all selected. Review storage again.",
            ));
        }
    }
    if reviewed.next().is_some() {
        return Err(Error::Refused("A reviewed drive disappeared."));
    }
    Ok(())
}

pub(crate) fn stop(disks: &[&Disk]) -> Result<()> {
    let mut groups = HashSet::new();
    let mut nodes = Vec::new();
    for disk in disks {
        stack_nodes(disk, &mut nodes);
        groups.extend(&disk.stacks.groups);
    }
    nodes.retain(|node| is_array(&node.kind));
    mounts::unmount(disks)?;
    crypto::close(disks)?;
    // UUIDs avoid deactivating an unrelated group with the same name.
    for id in groups {
        command::run(
            "vgchange",
            &["--activate", "n", "--select", &format!("vg_uuid={id}")],
        )?;
    }
    for node in nodes {
        raid::check(node, disks)?;
        command::run("mdadm", &["--stop", &node.path])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Disk, authorize};
    use serde_json::json;

    #[test]
    fn release_requires_every_member_and_the_same_links_as_review() {
        let disks = ["/dev/a", "/dev/b"].map(|path| {
            serde_json::from_value::<Disk>(json!({"type":"disk", "path":path,
                "linked":["/dev/a","/dev/b"]}))
            .expect("two linked disks")
        });
        let live = [&disks[0], &disks[1]];
        assert!(authorize(&live, disks.iter()).is_ok());
        assert!(authorize(&live[..1], disks[..1].iter()).is_err());
        let mut stale = disks.clone();
        stale[1].linked.clear();
        assert!(authorize(&live, stale.iter()).is_err());
    }
}
