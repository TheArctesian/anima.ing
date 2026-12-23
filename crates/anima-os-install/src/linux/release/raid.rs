//! A missing member must never prompt assembly or recovery. For a native md
//! array, compare the kernel's present members with the confirmed backing
//! devices, independently of the intended number of redundant copies.
use super::{Disk, Error, Result, Stacks, command, is_array};
use std::{
    collections::HashSet,
    fs,
    os::unix::fs::{FileTypeExt as _, MetadataExt as _},
    path::PathBuf,
};

const REFUSED: Error =
    Error::Refused("RAID membership could not be verified. Rescan the drives before installation.");

fn native(version: &str) -> bool {
    matches!(version, "0.90" | "0.90.0" | "1.0" | "1.1" | "1.2")
}

fn sysfs(node: &Disk) -> Result<PathBuf> {
    let device = fs::metadata(&node.path)?;
    let number = super::super::hold::number(device.rdev());
    if !device.file_type().is_block_device() || node.number.as_ref() != Some(&number) {
        return Err(REFUSED);
    }
    Ok(PathBuf::from("/sys/dev/block").join(number))
}

fn matches_signature(output: &str, uuid: &str) -> bool {
    let mut types = output.lines().filter_map(|s| s.strip_prefix("TYPE="));
    let mut ids = output.lines().filter_map(|s| s.strip_prefix("UUID="));
    let mut versions = output.lines().filter_map(|s| s.strip_prefix("VERSION="));
    types.next() == Some("linux_raid_member")
        && ids.next() == Some(uuid)
        && versions.next().is_some_and(native)
        && types.next().is_none()
        && ids.next().is_none()
        && versions.next().is_none()
}

fn dormant(node: &Disk, uuid: &str) -> Result<()> {
    if !node.children().is_empty() || fs::read_dir(sysfs(node)?.join("holders"))?.next().is_some() {
        return Err(REFUSED);
    }
    // Low-level probing bypasses the blkid cache and refuses ambiguous signatures.
    let bytes = command::capture(
        "blkid",
        &[
            "-p", "-o", "export", "-s", "TYPE", "-s", "UUID", "-s", "VERSION", &node.path,
        ],
    )?;
    if !matches_signature(std::str::from_utf8(&bytes).map_err(|_| REFUSED)?, uuid) {
        return Err(REFUSED);
    }
    Ok(())
}

pub(super) fn inspect(node: &Disk, found: &mut Stacks) {
    let signature = node.fstype.as_deref().unwrap_or_default();
    if signature.ends_with("_raid_member") && signature != "linux_raid_member" {
        // Firmware and external containers may manage other devices outside md.
        found.blocked = true;
    }
    if signature == "linux_raid_member" {
        found.reset.insert(super::Reset::Raid);
        // Include dormant siblings of an assembled array in the same confirmation.
        if let Some(uuid) = node.uuid.as_deref().filter(|s| !s.is_empty()) {
            found.layers.insert(format!("md:{uuid}"));
            if !node.children().iter().any(|n| is_array(&n.kind)) {
                found.blocked |= dormant(node, uuid).is_err();
            }
        } else {
            found.blocked = true;
        }
    }
    for child in node.children() {
        inspect(child, found);
    }
}

fn backing<'a>(disk: &'a Disk, array: &Disk, members: &mut HashSet<&'a str>) -> Result<()> {
    for child in disk.children() {
        if child.path == array.path {
            if child.number != array.number || !matches!(disk.kind.as_str(), "disk" | "part") {
                return Err(REFUSED);
            }
            members.insert(disk.number.as_deref().ok_or(REFUSED)?);
        } else if disk.kind == "disk" && child.kind == "part" {
            backing(child, array, members)?;
        }
    }
    Ok(())
}

fn verify_members(array: &Disk, disks: &[&Disk], slaves: &HashSet<String>) -> Result<()> {
    let mut expected = HashSet::new();
    for disk in disks {
        backing(disk, array, &mut expected)?;
    }
    if expected.is_empty()
        || expected.len() != slaves.len()
        || !expected.iter().all(|number| slaves.contains(*number))
    {
        return Err(REFUSED);
    }
    Ok(())
}

pub(super) fn check(node: &Disk, disks: &[&Disk]) -> Result<()> {
    let dir = sysfs(node)?;
    if !native(fs::read_to_string(dir.join("md/metadata_version"))?.trim()) {
        return Err(REFUSED);
    }
    let mut slaves = HashSet::new();
    for link in fs::read_dir(dir.join("slaves"))? {
        let number = fs::read_to_string(link?.path().join("dev"))?;
        slaves.insert(number.trim().to_owned());
    }
    verify_members(node, disks, &slaves)
}

#[cfg(test)]
mod tests {
    use super::{Disk, HashSet, Stacks, inspect, matches_signature, verify_members};
    use serde_json::json;

    #[test]
    fn external_or_unidentified_member_cannot_be_reset_as_an_empty_disk() {
        for signature in ["isw_raid_member", "ddf_raid_member", "linux_raid_member"] {
            let disk: Disk = serde_json::from_value(json!({
                "type":"disk","path":"/dev/sda","fstype":signature
            }))
            .expect("member without a verifiable native array");
            let mut stacks = Stacks::default();
            inspect(&disk, &mut stacks);
            assert!(stacks.blocked);
        }
    }

    #[test]
    fn degraded_array_requires_exactly_the_confirmed_present_members() {
        let disk: Disk = serde_json::from_value(json!({
            "type":"disk", "path":"/dev/sda", "maj:min":"8:0",
            "children":[{"type":"part","path":"/dev/sda1","maj:min":"8:1",
                "children":[{"type":"raid1","path":"/dev/md0","maj:min":"9:0"}]}]
        }))
        .expect("one survivor");
        let array = &disk.children[0].children[0];
        let mut slaves = HashSet::from(["8:1".to_owned()]);
        assert!(verify_members(array, &[&disk], &slaves).is_ok());
        slaves.insert("8:17".to_owned());
        assert!(verify_members(array, &[&disk], &slaves).is_err());
        slaves.remove("8:1");
        assert!(verify_members(array, &[&disk], &slaves).is_err());
        slaves.clear();
        assert!(verify_members(array, &[&disk], &slaves).is_err());
    }

    #[test]
    fn dormant_member_requires_an_unambiguous_matching_native_signature() {
        let text = "TYPE=linux_raid_member\nUUID=pool\nVERSION=1.2\n";
        assert!(matches_signature(text, "pool"));
        assert!(!matches_signature(text, "stale"));
        assert!(!matches_signature(
            &text.replace("1.2", "external:imsm"),
            "pool"
        ));
        assert!(!matches_signature(&text.repeat(2), "pool"));
    }
}
