//! PCI hints explain why drives can be absent from lsblk. A controller alone
//! says nothing about the eligibility of a drive or the presence of an array.
use anima_os_hardware::pci::DEVICES;
use std::{fs, io, path::Path};

#[derive(PartialOrd, Ord, PartialEq, Eq)]
enum Hint {
    Raid,
    Intel,
    Unbound,
    IntelUnbound,
}

#[must_use]
pub fn advice() -> Option<&'static str> {
    diagnose(Path::new(DEVICES)).map(|hint| match hint {
        Hint::Raid => "RAID controller detected. If drives are missing, check which volumes the controller presents to the operating system.",
        Hint::Intel => "Intel VMD or RAID controller detected. If drives are missing, check the manufacturer's Intel RST documentation before changing any settings.",
        Hint::Unbound => "A storage controller has no driver. Check Linux driver support for this computer and try newer installation media.",
        Hint::IntelUnbound => "An Intel RAID controller has no driver. Check Intel RST or VMD support for this computer and try newer installation media.",
    })
}

fn diagnose(root: &Path) -> Option<Hint> {
    fs::read_dir(root)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| controller(&entry.path()))
        .max()
}

fn controller(path: &Path) -> Option<Hint> {
    let class = fs::read_to_string(path.join("class")).ok()?;
    let code = u32::from_str_radix(class.trim().strip_prefix("0x")?, 16).ok()?;
    if code >> 16 != 0x01 {
        return None;
    }
    let raid = code >> 8 == 0x0104;
    let intel = raid && fs::read_to_string(path.join("vendor")).is_ok_and(|s| s.trim() == "0x8086");
    match fs::read_link(path.join("driver")) {
        Err(e) if e.kind() == io::ErrorKind::NotFound && path.is_dir() => Some(if intel {
            Hint::IntelUnbound
        } else {
            Hint::Unbound
        }),
        Ok(driver) if intel || driver.ends_with("vmd") => Some(Hint::Intel),
        Ok(_) if raid => Some(Hint::Raid),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Hint, diagnose};
    use std::{fs, os::unix::fs::symlink};

    #[test]
    fn only_storage_devices_without_a_driver_warn_about_missing_support() {
        let root = tempfile::tempdir().unwrap();
        let device = root.path().join("0000:00:01.0");
        fs::create_dir(&device).unwrap();
        fs::write(device.join("class"), "0x030000\n").unwrap();
        assert!(diagnose(root.path()).is_none());
        fs::write(device.join("class"), "0x010802\n").unwrap();
        assert!(matches!(diagnose(root.path()), Some(Hint::Unbound)));
        symlink("../../drivers/nvme", device.join("driver")).unwrap();
        assert!(diagnose(root.path()).is_none());
    }

    #[test]
    fn distinguish_bound_raid_from_missing_intel_driver() {
        let root = tempfile::tempdir().unwrap();
        let raid = root.path().join("0000:00:01.0");
        fs::create_dir(&raid).unwrap();
        fs::write(raid.join("class"), "0x010400").unwrap();
        symlink("../../drivers/megaraid_sas", raid.join("driver")).unwrap();
        assert!(matches!(diagnose(root.path()), Some(Hint::Raid)));
        let intel = root.path().join("0000:00:02.0");
        fs::create_dir(&intel).unwrap();
        fs::write(intel.join("class"), "0x010400").unwrap();
        fs::write(intel.join("vendor"), "0x8086\n").unwrap();
        assert!(matches!(diagnose(root.path()), Some(Hint::IntelUnbound)));
        symlink("../../drivers/vmd", intel.join("driver")).unwrap();
        assert!(matches!(diagnose(root.path()), Some(Hint::Intel)));
    }
}
