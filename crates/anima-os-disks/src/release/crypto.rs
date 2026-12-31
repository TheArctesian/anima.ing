//! Never unlock a volume to erase it. Close only a direct LUKS mapping
//! whose single backing device and LUKS identifier we can still verify.
use super::{Disk, Error, Result, Stacks, command};
use std::{fs, path::Path};
use uuid::Uuid;

const UNSAFE: &str = "Cannot verify the encrypted volume. Close it and rescan drives.";

fn encrypted(node: &Disk) -> bool {
    matches!(
        node.fstype.as_deref(),
        Some("crypto_LUKS" | "BitLocker" | "bitlocker")
    )
}

fn direct(parent: &Disk, mapping: &Disk) -> bool {
    matches!(parent.kind.as_str(), "disk" | "part")
        && parent.fstype.as_deref() == Some("crypto_LUKS")
        && parent.children.len() == 1
        && mapping.kind == "crypt"
        && mapping.children.is_empty()
        && matches!(
            mapping.fstype.as_deref(),
            None | Some("ext2" | "ext3" | "ext4" | "xfs" | "vfat" | "ntfs" | "exfat" | "swap")
        )
}

pub(super) fn inspect(node: &Disk, found: &mut Stacks) {
    if encrypted(node) {
        found.reset.insert(super::Reset::Encrypted);
        found.blocked |= !matches!(node.kind.as_str(), "part" | "disk");
    }
    for child in node.children() {
        if child.kind == "crypt" || encrypted(node) {
            found.reset.insert(super::Reset::Encrypted);
            found.blocked |= !direct(node, child)
                || verified_name(Path::new("/sys/dev/block"), node, child).is_err();
        }
        inspect(child, found);
    }
}

fn verified_name(sys: &Path, parent: &Disk, mapping: &Disk) -> Result<String> {
    let number = mapping.number.as_deref().ok_or(Error::Refused(UNSAFE))?;
    let uuid = parent
        .uuid
        .as_deref()
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or(Error::Refused(UNSAFE))?;
    if !number.bytes().all(|b| b.is_ascii_digit() || b == b':') || !number.contains(':') {
        return Err(Error::Refused(UNSAFE));
    }
    let dir = sys.join(number);
    let mut slaves = fs::read_dir(dir.join("slaves"))?;
    let slave = slaves.next().ok_or(Error::Refused(UNSAFE))??;
    let backing = fs::read_to_string(slave.path().join("dev"))?;
    if slaves.next().is_some() || parent.number.as_deref() != Some(backing.trim()) {
        return Err(Error::Refused(UNSAFE));
    }
    let name = fs::read_to_string(dir.join("dm/name"))?;
    let name = name.trim_end_matches('\n');
    let identifier = fs::read_to_string(dir.join("dm/uuid"))?;
    if name.is_empty()
        || name.starts_with('-')
        || name.contains('/')
        || mapping.path != format!("/dev/mapper/{name}")
        || !["LUKS1", "LUKS2"].iter().any(|kind| {
            identifier.trim_end_matches('\n') == format!("CRYPT-{kind}-{}-{name}", uuid.simple())
        })
    {
        return Err(Error::Refused(UNSAFE));
    }
    Ok(name.to_owned())
}

pub(super) fn close(disks: &[&Disk]) -> Result<()> {
    for disk in disks {
        for parent in std::iter::once(*disk).chain(disk.children()) {
            for child in parent.children().iter().filter(|d| d.kind == "crypt") {
                if !direct(parent, child) {
                    return Err(Error::Refused(UNSAFE));
                }
                let name = verified_name(Path::new("/sys/dev/block"), parent, child)?;
                command::run("cryptsetup", &["close", &name])?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn locked_signatures_need_confirmation_without_unlocking() {
        for kind in ["crypto_LUKS", "BitLocker"] {
            let disk: Disk = serde_json::from_value(json!({
                "path":"/dev/sda","type":"disk","fstype":kind
            }))
            .expect("closed volume");
            let mut found = Stacks::default();
            inspect(&disk, &mut found);
            assert!(found.reset.contains(&super::super::Reset::Encrypted) && !found.blocked);
            assert!(close(&[&disk]).is_ok());
        }
    }

    fn fixture() -> Disk {
        serde_json::from_value(json!({
            "path":"/dev/sda1","type":"part","maj:min":"8:1","fstype":"crypto_LUKS",
            "uuid":"12345678-1234-1234-1234-123456789012",
            "children":[{"path":"/dev/mapper/home","type":"crypt","maj:min":"253:0","fstype":"ext4"}]
        })).expect("LUKS partition")
    }

    #[test]
    fn unknown_or_shared_mapping_is_not_a_simple_luks_volume() {
        let mut parent = fixture();
        assert!(direct(&parent, &parent.children[0]));
        parent.children[0].fstype = Some("LVM2_member".into());
        assert!(!direct(&parent, &parent.children[0]));
        parent.children[0].fstype = None;
        parent.fstype = None;
        assert!(!direct(&parent, &parent.children[0]));
    }

    #[test]
    fn mapping_is_bound_to_reviewed_luks_id_and_one_parent() -> std::io::Result<()> {
        let temp = tempfile::tempdir()?;
        let sys = temp.path();
        let dir = sys.join("253:0");
        fs::create_dir_all(dir.join("slaves/sda1"))?;
        fs::create_dir_all(dir.join("dm"))?;
        let parent = fixture();
        let name = || verified_name(sys, &parent, &parent.children[0]);
        fs::write(dir.join("dm/name"), "home\n")?;
        fs::write(
            dir.join("dm/uuid"),
            "CRYPT-LUKS2-12345678123412341234123456789012-home\n",
        )?;
        fs::write(dir.join("slaves/sda1/dev"), "8:1\n")?;
        assert_eq!(name().expect("verified name"), "home");
        fs::write(dir.join("slaves/sda1/dev"), "8:2\n")?;
        assert!(name().is_err());
        fs::write(dir.join("slaves/sda1/dev"), "8:1\n")?;
        fs::create_dir(dir.join("slaves/other"))?;
        assert!(name().is_err());
        fs::remove_dir(dir.join("slaves/other"))?;
        fs::write(dir.join("dm/uuid"), "CRYPT-LUKS2-wrong-home\n")?;
        assert!(name().is_err());
        Ok(())
    }
}
