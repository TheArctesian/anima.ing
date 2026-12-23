//! A swap signature alone is never permission to stop a swap area.
//! Only a direct partition of a reviewed disk may be released.
use super::{Disk, Error, Result, command};
use std::{
    fs,
    os::unix::fs::{FileTypeExt as _, MetadataExt as _},
    path::Path,
};

const REFUSE: Error =
    Error::Refused("Active swap changed or could not be verified. Rescan the drives.");
const LOW_MEMORY: Error =
    Error::Refused("Insufficient available memory to stop swap. Close applications and rescan.");

fn marked(node: &Disk) -> bool {
    node.mountpoints
        .iter()
        .flatten()
        .flatten()
        .any(|p| p == "[SWAP]")
}

pub(super) fn active(node: &Disk) -> bool {
    marked(node) || node.children().iter().any(active)
}

fn direct(part: &Disk) -> bool {
    part.kind == "part"
        && !part.ro
        && !part.rm
        && part.children().is_empty()
        && part.fstype.as_deref() == Some("swap")
        && part
            .mountpoints
            .as_ref()
            .is_some_and(|mounts| matches!(mounts.as_slice(), [Some(p)] if p == "[SWAP]"))
}

fn usage(table: &str, path: &str) -> Option<u64> {
    let mut entries = table
        .lines()
        .map(str::split_ascii_whitespace)
        .filter(|fields| fields.clone().next() == Some(path));
    let mut entry = entries.next()?;
    if entries.next().is_some() || entry.nth(1)? != "partition" {
        return None;
    }
    let size = entry.next()?.parse::<u64>().ok()?;
    let used = entry.next()?.parse::<u64>().ok()?;
    (size != 0 && used <= size).then_some(used)
}

// Both kernel interfaces express these quantities in KiB. Leave headroom
// for the live desktop, the installer and changes during swapoff.
fn enough(memory: &str, used: u64) -> bool {
    memory
        .lines()
        .find_map(|line| {
            let mut fields = line.strip_prefix("MemAvailable:")?.split_ascii_whitespace();
            let kib = fields.next()?.parse::<u64>().ok()?;
            (fields.next()? == "kB").then_some(kib)
        })
        .is_some_and(|kib| kib > used.saturating_add(256 * 1024))
}

fn verify(parent: &Disk, part: &Disk) -> Result<u64> {
    let path = Path::new(&part.path);
    if !direct(part) || path.parent() != Some(Path::new("/dev")) {
        return Err(REFUSE);
    }
    let metadata = fs::symlink_metadata(path)?;
    let number = super::super::hold::number(metadata.rdev());
    let sys = Path::new("/sys/dev/block").join(&number);
    if !metadata.file_type().is_block_device()
        || part.number.as_ref() != Some(&number)
        || !sys.join("partition").is_file()
        || parent.number.as_deref() != Some(fs::read_to_string(sys.join("../dev"))?.trim())
        || fs::read_dir(sys.join("holders"))?.next().is_some()
    {
        return Err(REFUSE);
    }
    usage(&fs::read_to_string("/proc/swaps")?, &part.path).ok_or(REFUSE)
}

fn check_memory(used: u64) -> Result<()> {
    if !enough(&fs::read_to_string("/proc/meminfo")?, used) {
        return Err(LOW_MEMORY);
    }
    Ok(())
}

fn targets<'a>(disks: &[&'a Disk]) -> Result<Vec<(&'a Disk, &'a Disk)>> {
    let mut found = Vec::new();
    let mut total = 0_u64;
    for &disk in disks.iter().filter(|d| active(d)) {
        if disk.kind != "disk"
            || marked(disk)
            || disk.rm
            || disk.ro
            || disk.tran.as_deref() == Some("usb")
            || disk.installer_medium()
        {
            return Err(REFUSE);
        }
        for part in disk.children().iter().filter(|p| active(p)) {
            total = total.checked_add(verify(disk, part)?).ok_or(REFUSE)?;
            found.push((disk, part));
        }
    }
    if !found.is_empty() {
        check_memory(total)?;
    }
    Ok(found)
}

pub(super) fn eligible(disk: &Disk) -> bool {
    targets(&[disk]).is_ok()
}

pub(super) fn stop(disks: &[&Disk]) -> Result<()> {
    for (disk, part) in targets(disks)? {
        check_memory(verify(disk, part)?)?;
        command::run("swapoff", &["--", &part.path])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Disk, active, direct, enough, usage};
    use serde_json::json;

    #[test]
    fn only_the_exact_active_partition_counts() {
        let table = "Filename Type Size Used Priority\n/dev/sda11 partition 500 9 -2\n/dev/sda1 partition 100 42 -3\n/swap file 200 6 -4\n";
        assert_eq!(usage(table, "/dev/sda1"), Some(42));
        assert_eq!(usage(table, "/swap"), None);
        assert_eq!(usage(table, "/dev/sdb1"), None);
        assert_eq!(usage(&table.repeat(2), "/dev/sda1"), None);
        assert_eq!(usage("/dev/sda1 partition 1 2 -1", "/dev/sda1"), None);
    }

    #[test]
    fn available_ram_must_cover_usage_and_headroom() {
        let memory = "MemTotal: 500000 kB\nMemAvailable: 262245 kB";
        assert!(enough(memory, 100));
        assert!(!enough(memory, 101));
        assert!(!enough(memory, u64::MAX));
        assert!(!enough("MemFree: 900000 kB", 0));
    }

    #[test]
    fn layered_and_multiply_used_swap_are_not_plain_partitions() {
        let mut disk: Disk = serde_json::from_value(json!({
            "path":"/dev/sda","type":"disk","children":[
                {"path":"/dev/sda1","type":"part","fstype":"swap","mountpoints":["[SWAP]"]}
            ]
        }))
        .expect("synthetic swap");
        assert!(active(&disk));
        let part = &mut disk.children[0];
        assert!(direct(part));
        part.kind = "lvm".into();
        assert!(!direct(part));
        part.kind = "part".into();
        part.mountpoints = Some(vec![Some("[SWAP]".into()), Some("/iso".into())]);
        assert!(!direct(part));
    }
}
