//! Link native filesystem members by pool identity, never by the pool label.
//! The installer does not mount, import, export or repair a pool to erase it.
use super::{Disk, Reset, Stacks};
use std::path::Path;
use uuid::Uuid;

pub(super) fn inspect(node: &Disk, found: &mut Stacks) {
    match node.fstype.as_deref() {
        Some("zfs_member") => {
            found.reset.insert(Reset::Zfs);
            let id = node.uuid.as_deref().and_then(|s| s.parse::<u64>().ok());
            if let Some(guid) = id.filter(|&n| n != 0) {
                found.layers.insert(format!("zfs:{guid}"));
            } else {
                found.blocked = true;
            }
            // An imported pool need not have any mounted dataset. Without
            // an authoritative import list, refuse if the driver can be active.
            found.blocked |= node.mounted()
                || !node.children().is_empty()
                || ["/sys/module/zfs", "/proc/spl/kstat/zfs", "/dev/zfs"]
                    .iter()
                    .any(|path| Path::new(path).try_exists().unwrap_or(true));
        }
        Some("btrfs") => {
            let id = node.uuid.as_deref().and_then(|s| Uuid::parse_str(s).ok());
            if let Some(fsid) = id.filter(|uuid| !uuid.is_nil()) {
                found.layers.insert(format!("btrfs:{fsid}"));
                // A mount may only show up on one member in lsblk.
                // Discovery alone does not expose the mounted allocation tree.
                found.blocked |= node.mounted()
                    || !node.children().is_empty()
                    || Path::new("/sys/fs/btrfs")
                        .join(fsid.to_string())
                        .join("allocation")
                        .try_exists()
                        .unwrap_or(true);
            } else {
                found.blocked = true;
            }
        }
        Some("zfs") => found.blocked = true,
        _ => {}
    }
    for child in node.children() {
        inspect(child, found);
    }
}

#[cfg(test)]
mod tests {
    use super::{Disk, Stacks, inspect};
    use serde_json::json;

    const FSID: &str = "f0010000-0000-4000-8000-111111111111";

    fn member(kind: &str, uuid: &str, mount: Option<&str>) -> Stacks {
        let disk: Disk = serde_json::from_value(json!({
            "path":"/dev/test","type":"disk","children":[
                {"path":"/dev/test1","type":"part","label":"data","fstype":kind,
                 "uuid":uuid,"mountpoints":[mount]}
            ]
        }))
        .expect("one filesystem on a partition");
        let mut found = Stacks::default();
        inspect(&disk, &mut found);
        found
    }

    #[test]
    fn a_mounted_member_blocks_its_peers_even_if_their_ids_use_different_case() {
        let mounted = member("btrfs", FSID, Some("/media/data"));
        let other = member("btrfs", &FSID.to_uppercase(), None);
        assert!(mounted.blocked);
        assert!(!mounted.layers.is_disjoint(&other.layers));
    }

    #[test]
    fn a_reused_pool_name_does_not_link_different_guids() {
        let first = member("zfs_member", "100", None);
        let second = member("zfs_member", "101", None);
        assert!(!first.layers.is_empty());
        assert!(first.layers.is_disjoint(&second.layers));
        for kind in ["btrfs", "zfs_member"] {
            for id in ["", "unknown", "0"] {
                assert!(member(kind, id, None).blocked);
            }
        }
    }
}
