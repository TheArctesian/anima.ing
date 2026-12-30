//! Only an explicit empty VG field in a successful pvs listing proves an
//! unassigned physical volume. A missing row cannot authorize its erasure.
use super::{Disk, Stacks, command, paths};
use std::collections::{BTreeMap, HashSet};

#[derive(Default)]
pub(super) struct Inventory {
    groups: BTreeMap<String, Vec<String>>,
    unassigned: HashSet<String>,
}

fn has_pv(node: &Disk) -> bool {
    node.kind == "lvm"
        || node.fstype.as_deref() == Some("LVM2_member")
        || node.children().iter().any(has_pv)
}

pub(super) fn inventory(disks: &[Disk]) -> Inventory {
    if !disks.iter().any(has_pv) {
        return Inventory::default();
    }
    command::capture(
        "pvs",
        &[
            "--noheadings",
            "--separator",
            "|",
            "--options",
            "vg_uuid,pv_name",
        ],
    )
    .ok()
    .and_then(|bytes| Inventory::parse(std::str::from_utf8(&bytes).ok()?))
    .unwrap_or_default()
}

impl Inventory {
    fn parse(text: &str) -> Option<Self> {
        let mut listing = Self::default();
        let mut seen = HashSet::new();
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
            let (id, member) = line.split_once('|')?;
            let (id, member) = (id.trim(), member.trim());
            if member.is_empty() || member.contains('|') {
                return None;
            }
            // Missing PVs can all have the placeholder "[unknown]". They
            // still belong to their groups, which must stay blocked.
            if member.starts_with("/dev/") && !seen.insert(member) {
                return None;
            }
            if id.is_empty() {
                listing.unassigned.insert(member.to_owned());
            } else if id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                listing
                    .groups
                    .entry(id.to_owned())
                    .or_default()
                    .push(member.to_owned());
            } else {
                return None;
            }
        }
        Some(listing)
    }

    pub(super) fn inspect(&self, disk: &Disk, known: &HashSet<&str>, found: &mut Stacks) {
        let mut own = HashSet::new();
        paths(disk, &mut own);
        let mut assigned = HashSet::new();
        for (id, members) in &self.groups {
            if members.iter().any(|m| own.contains(m.as_str())) {
                found.groups.push(id.clone());
                found.blocked |= members.iter().any(|m| !known.contains(m.as_str()));
                assigned.extend(members.iter().map(String::as_str));
            }
        }
        Self::check_nodes(disk, (&assigned, &self.unassigned), false, found);
    }

    // Check every signature even on disks with another, readable group.
    fn check_nodes(
        node: &Disk,
        membership: (&HashSet<&str>, &HashSet<String>),
        in_group: bool,
        found: &mut Stacks,
    ) {
        let (assigned, unassigned) = membership;
        let member = assigned.contains(node.path.as_str());
        let signed = node.fstype.as_deref() == Some("LVM2_member");
        if unassigned.contains(&node.path) {
            if signed && node.children().is_empty() {
                found.reset.insert(super::Reset::Orphan);
            } else {
                found.unreadable = true;
            }
        } else if (signed && !member) || (node.kind == "lvm" && !in_group) {
            found.unreadable = true;
        }
        for child in node.children() {
            Self::check_nodes(child, membership, member || in_group, found);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Disk, Inventory, Stacks, paths};
    use serde_json::json;
    use std::collections::HashSet;

    fn inspect(list: &str, active: bool) -> Stacks {
        let children = if active {
            json!([{"path":"/dev/mapper/data","type":"lvm"}])
        } else {
            json!([])
        };
        let disk: Disk = serde_json::from_value(json!({
            "path":"/dev/sda","type":"disk","children":[
                {"path":"/dev/sda1","type":"part","fstype":"LVM2_member","children":children},
                {"path":"/dev/sda2","type":"part","fstype":"LVM2_member"}
            ]
        }))
        .expect("two physical volumes");
        let mut known = HashSet::new();
        paths(&disk, &mut known);
        let mut found = Stacks::default();
        Inventory::parse(list)
            .unwrap_or_default()
            .inspect(&disk, &known, &mut found);
        found
    }

    #[test]
    fn only_assigned_volumes_contribute_group_ids_to_stop() {
        let found = inspect("  |/dev/sda1\n vg-2|/dev/sda2\n", false);
        assert!(
            found.reset.contains(&super::super::Reset::Orphan)
                && !found.unreadable
                && !found.blocked
        );
        assert_eq!(found.groups, ["vg-2"]);
    }

    #[test]
    fn ambiguous_or_missing_rows_never_authorize_a_reset() {
        for listing in [
            "",
            "bad row",
            "vg-2|/dev/sda2",
            "|/dev/sda1\nvg-1|/dev/sda1\nvg-2|/dev/sda2",
        ] {
            assert!(inspect(listing, false).unreadable);
        }
        assert!(inspect("|/dev/sda1\nvg-2|/dev/sda2", true).unreadable);
    }

    #[test]
    fn missing_member_blocks_even_with_an_unassigned_pv() {
        let found = inspect("|/dev/sda1\nvg-2|/dev/sda2\nvg-2|[unknown]", false);
        assert!(found.blocked);
    }
}
