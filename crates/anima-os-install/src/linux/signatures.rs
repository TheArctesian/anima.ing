//! Read-only clues for Storage and Review. A label is a hint, never erase authority.
use anima_os_disks::{disks::Disk, unfinished};
use std::collections::BTreeSet;

type Hints = BTreeSet<&'static str>;

pub fn describe(disk: &Disk) -> Vec<String> {
    let mut hints = Hints::new();
    if unfinished::detected(disk) {
        hints.insert("Possible interrupted installation");
    }
    if disk.labeled() {
        hints.insert("Anima OS labels");
    }
    if disk.mounted() {
        hints.insert("Mounted or in use");
    }
    collect(disk, &mut hints);
    hints.into_iter().map(str::to_owned).collect()
}

fn filesystem(fs: &str) -> Option<&'static str> {
    match fs {
        "ntfs" | "ntfs3" => Some("NTFS"),
        "BitLocker" | "bitlocker" => Some("BitLocker encryption"),
        "crypto_LUKS" => Some("LUKS encryption"),
        "zfs_member" => Some("ZFS pool"),
        "btrfs" => Some("Btrfs"),
        "ext4" => Some("ext4"),
        "xfs" => Some("XFS"),
        _ => None,
    }
}

fn collect(node: &Disk, hints: &mut Hints) {
    let fs = node.fstype.as_deref().unwrap_or_default();
    hints.extend(filesystem(fs));
    if fs == "LVM2_member" || node.kind == "lvm" {
        hints.insert("LVM");
    }
    if fs == "linux_raid_member" || node.kind == "md" || node.kind.starts_with("raid") {
        hints.insert("Linux RAID");
    }
    if node.kind == "crypt" {
        hints.insert("Open encrypted volume");
    }
    for label in [node.label.as_deref(), node.partlabel.as_deref()]
        .into_iter()
        .flatten()
    {
        operating_system(label, hints);
    }
    if node.kind == "lvm"
        && let Some(name) = node.path.strip_prefix("/dev/mapper/")
    {
        operating_system(name, hints);
    }
    for child in node.children() {
        collect(child, hints);
    }
}

// Restrict output to fixed names. Never display untrusted volume names or
// infer a specific OS from a filesystem used by several operating systems.
fn operating_system(name: &str, hints: &mut Hints) {
    let first = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default();
    let hint = match first.to_ascii_lowercase().as_str() {
        "fedora" => "Possible Fedora",
        "almalinux" => "Possible AlmaLinux",
        "ubuntu" => "Possible Ubuntu",
        "proxmox" | "pve" => "Possible Proxmox",
        "truenas" | "freenas" => "Possible TrueNAS",
        "windows" | "microsoft" => "Possible Windows",
        _ => return,
    };
    hints.insert(hint);
}

#[cfg(test)]
mod tests {
    use super::describe;
    use serde_json::json;

    #[test]
    fn deduplicates_nested_hints_without_revealing_names() {
        let disk = serde_json::from_value(json!({
            "path":"/dev/sda","type":"disk","children":[
                {"path":"/dev/sda1","type":"part","fstype":"LVM2_member","children":[
                    {"path":"/dev/mapper/almalinux-private","type":"lvm","fstype":"xfs"},
                    {"path":"/dev/mapper/almalinux-home","type":"lvm","fstype":"xfs"}
                ]}
            ]
        }))
        .expect("LVM tree");
        assert_eq!(describe(&disk), ["LVM", "Possible AlmaLinux", "XFS"]);
    }

    #[test]
    fn generic_data_filesystems_do_not_identify_an_operating_system() {
        for (fs, expected) in [
            ("ntfs", "NTFS"),
            ("zfs_member", "ZFS pool"),
            ("btrfs", "Btrfs"),
        ] {
            let disk = serde_json::from_value(json!({
                "path":"/dev/sda","type":"disk","fstype":fs,"label":"archive-windows"
            }))
            .expect("data disk");
            assert_eq!(describe(&disk), [expected]);
        }
    }
}
