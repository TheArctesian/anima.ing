//! Release only plain local filesystems mounted beneath the live desktop's
//! media directories. Swap has a separate device and memory check before release.
use super::{Disk, Error, Result, Stacks, command, swap};
use std::{fs, os::unix::fs::MetadataExt as _, path::Path};

const TABLE: &str = "/proc/self/mountinfo";

pub(super) fn inspect(disk: &Disk, found: &mut Stacks) {
    if disk.mounted() {
        found.unmount = swap::eligible(disk)
            && fs::read_to_string(TABLE).is_ok_and(|table| checked(disk, &table, &mut Vec::new()));
    }
}

pub(super) fn unmount(disks: &[&Disk]) -> Result<()> {
    let mut targets = Vec::new();
    for disk in disks.iter().filter(|disk| disk.mounted()) {
        if !disk.stacks.unmount || !checked(disk, &fs::read_to_string(TABLE)?, &mut targets) {
            return Err(changed());
        }
    }
    swap::stop(disks)?;
    for (number, path) in targets {
        if !visible(number, path) || !matches_mount(&fs::read_to_string(TABLE)?, number, path) {
            return Err(changed());
        }
        command::run(
            "umount",
            &["--internal-only", "--no-canonicalize", "--", path],
        )?;
    }
    Ok(())
}

// The mount table can still list a mount hidden behind a replaced parent.
// The visible path must resolve directly to the same block device.
fn visible(number: &str, path: &str) -> bool {
    fs::canonicalize(path).is_ok_and(|real| real == Path::new(path))
        && fs::metadata(path).is_ok_and(|metadata| {
            let device = metadata.dev();
            format!(
                "{}:{}",
                rustix::fs::major(device),
                rustix::fs::minor(device)
            ) == number
        })
}

fn changed() -> Error {
    Error::Refused("A mounted volume changed. Rescan drives and review the selection again.")
}

fn checked<'a>(node: &'a Disk, table: &str, targets: &mut Vec<(&'a str, &'a str)>) -> bool {
    for path in node
        .mountpoints
        .iter()
        .flatten()
        .flatten()
        .filter(|p| !p.is_empty())
    {
        if path == "[SWAP]" && node.fstype.as_deref() == Some("swap") {
            continue;
        }
        let Some(number) = node.number.as_deref() else {
            return false;
        };
        if !matches!(node.kind.as_str(), "part" | "disk" | "crypt")
            || !node.children().is_empty()
            || !matches_mount(table, number, path)
            || targets.iter().any(|&(seen, _)| seen == number)
        {
            return false;
        }
        targets.push((number, path));
    }
    node.children()
        .iter()
        .all(|child| checked(child, table, targets))
}

fn media_path(path: &str) -> Option<&str> {
    let base = ["/media/", "/run/media/"]
        .into_iter()
        .find(|base| path.starts_with(base))?;
    let safe = !path.chars().any(char::is_control)
        && path[base.len()..]
            .split('/')
            .all(|p| !matches!(p, "" | "." | ".."));
    safe.then_some(base)
}

// mountinfo escapes spaces and backslashes in path fields. Compare the
// kernel's device number, not its source string (which may be an alias).
fn matches_mount(table: &str, number: &str, path: &str) -> bool {
    let Some(base) = media_path(path) else {
        return false;
    };
    let target = path.replace('\\', "\\134").replace(' ', "\\040");
    let mut found = false;
    for line in table.lines() {
        let Some((left, right)) = line.split_once(" - ") else {
            return false;
        };
        let mut fields = left.split_ascii_whitespace().skip(2);
        let (Some(device), Some(root), Some(at)) = (fields.next(), fields.next(), fields.next())
        else {
            return false;
        };
        if device == number || at == target {
            if found || device != number || at != target || root != "/" || !local_fs(right) {
                return false;
            }
            found = true;
        } else if at.starts_with(base) && (below(at, &target) || below(&target, at)) {
            return false;
        }
    }
    found
}

fn below(path: &str, parent: &str) -> bool {
    path.strip_prefix(parent)
        .is_some_and(|tail| tail.starts_with('/'))
}

fn local_fs(right: &str) -> bool {
    let mut fields = right.split_ascii_whitespace();
    matches!(
        fields.next(),
        Some("ext2" | "ext3" | "ext4" | "xfs" | "ntfs3" | "exfat" | "vfat")
    ) && fields
        .next()
        .is_some_and(|source| source.starts_with("/dev/"))
}

#[cfg(test)]
mod tests {
    use super::{Disk, checked, matches_mount};
    use serde_json::json;

    const SIMPLE: &str = "10 2 8:1 / /media/user/Docs rw - ext4 /dev/sda1 rw";

    #[test]
    fn mount_must_be_unique_and_still_belong_to_the_reviewed_device() {
        let valid = |table: &str| matches_mount(table, "8:1", "/media/user/Docs");
        assert!(valid(SIMPLE));
        assert!(!valid(&SIMPLE.replace("8:1", "8:2")));
        assert!(!valid(&SIMPLE.replace(" / ", " /folder ")));
        assert!(!valid(&SIMPLE.replace("ext4", "btrfs")));
        for (number, target) in [
            ("8:2", "/media/user/Docs"),
            ("8:1", "/home"),
            ("8:2", "/media/user/Docs/child"),
            ("8:2", "/media/user"),
        ] {
            assert!(!valid(&format!(
                "{SIMPLE}\n11 2 {number} / {target} rw - xfs /dev/sdb1 rw"
            )));
        }
    }

    #[test]
    fn one_system_mount_or_swap_blocks_the_whole_drive() {
        let table = r"10 2 8:1 / /run/media/user/My\040Docs rw - xfs /dev/sda1 rw";
        let mut disk: Disk = serde_json::from_value(json!({
            "type":"disk", "path":"/dev/sda","children":[
                {"type":"part","path":"/dev/sda1","maj:min":"8:1","mountpoints":["/run/media/user/My Docs"]},
                {"type":"part","path":"/dev/sda2","maj:min":"8:2","mountpoints":[null]}
            ]
        })).expect("synthetic disk");
        let mut targets = Vec::new();
        assert!(checked(&disk, table, &mut targets));
        assert_eq!(targets, [("8:1", "/run/media/user/My Docs")]);
        for path in ["/", "/iso", "[SWAP]", "/media/../iso", "/media/"] {
            disk.children[1].mountpoints = Some(vec![Some(path.into())]);
            let mounts = format!("{table}\n11 2 8:2 / {path} rw - xfs /dev/sda2 rw");
            assert!(!checked(&disk, &mounts, &mut Vec::new()));
        }
    }
}
