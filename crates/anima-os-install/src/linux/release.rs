//! Old LVM volume groups and md arrays on a candidate disk: which disks can be
//! released, and how. The live system activates them on boot, so they show as
//! children of the disk even though nothing uses them.
use super::{Error, Result, command, disks::Disk};
use std::collections::HashSet;

/// What the live system found about the stacked layers (LVM, md) on one disk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stacks {
    blocked: bool,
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
    } else if disk.stacks.blocked {
        "Another drive in this storage pool is missing or cannot be erased."
    } else if disk.stacks.unreadable {
        "The LVM volumes on this disk cannot be read, so they cannot be stopped safely."
    } else if !disk.linked.is_empty() {
        return Verdict::NeedsRelease("All linked drives must be erased together.");
    } else if !disk.stacks.groups.is_empty() {
        return Verdict::NeedsRelease(RELEASE_NOTICE);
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

fn has_pv(node: &Disk) -> bool {
    node.kind == "lvm"
        || node.fstype.as_deref() == Some("LVM2_member")
        || node.children().iter().any(has_pv)
}

fn unassembled(node: &Disk) -> bool {
    (node.fstype.as_deref() == Some("linux_raid_member")
        && !node.children().iter().any(|d| is_array(&d.kind)))
        || node.children().iter().any(unassembled)
}

fn inspect(disk: &Disk, groups: &Groups, known: &HashSet<&str>) -> Stacks {
    let mut nodes = Vec::new();
    stack_nodes(disk, &mut nodes);
    let mut own = HashSet::new();
    paths(disk, &mut own);
    let mut found = Stacks {
        blocked: unassembled(disk),
        layers: nodes.iter().map(|n| n.path.clone()).collect(),
        ..Stacks::default()
    };
    for (id, members) in groups {
        if members.iter().any(|m| own.contains(m.as_str())) {
            found.groups.push(id.clone());
            found.blocked |= members.iter().any(|m| !known.contains(m.as_str()));
        }
    }
    found.unreadable = has_pv(disk) && found.groups.is_empty();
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
        let blocked = members.len() > anima_os_storage::MAX_VOLUMES + 1
            || members.iter().any(|&i| !disks[i].allowed());
        let mut names: Vec<_> = members.iter().map(|&i| disks[i].path.clone()).collect();
        names.sort();
        for i in members {
            disks[i].stacks.blocked |= blocked;
            disks[i].linked.clone_from(&names);
        }
    }
}

pub fn annotate(disks: &mut [Disk]) {
    let groups = if disks.iter().any(has_pv) {
        volume_groups().unwrap_or_default()
    } else {
        Vec::new()
    };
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

type Groups = Vec<(String, Vec<String>)>;

fn volume_groups() -> Option<Groups> {
    let bytes = command::capture(
        "pvs",
        &[
            "--noheadings",
            "--separator",
            "|",
            "--options",
            "vg_uuid,pv_name",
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
        if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') || member.is_empty() {
            return None;
        }
        match groups.iter_mut().find(|(known, _)| known == name) {
            Some((_, members)) => members.push(member.to_owned()),
            None => groups.push((name.to_owned(), vec![member.to_owned()])),
        }
    }
    Some(groups)
}

pub fn authorize<'a>(current: &[&Disk], reviewed: impl Iterator<Item = &'a Disk>) -> Result<()> {
    let mut reviewed = reviewed;
    for live in current {
        let chosen = reviewed
            .next()
            .ok_or(Error::Refused("Missing reviewed drive."))?;
        if live.path != chosen.path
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

pub fn stop(disks: &[&Disk]) -> Result<()> {
    let mut groups = HashSet::new();
    let mut nodes = Vec::new();
    for disk in disks {
        stack_nodes(disk, &mut nodes);
        groups.extend(&disk.stacks.groups);
    }
    nodes.retain(|node| is_array(&node.kind));
    for node in &nodes {
        command::run("mdadm", &["--detail", "--test", &node.path])?;
    }
    // UUIDs avoid deactivating an unrelated group with the same name.
    for id in groups {
        command::run(
            "vgchange",
            &["--activate", "n", "--select", &format!("vg_uuid={id}")],
        )?;
    }
    for node in nodes {
        command::run("mdadm", &["--stop", &node.path])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Disk, authorize, parse_groups};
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
