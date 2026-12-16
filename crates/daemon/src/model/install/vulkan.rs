//! Preflight the optional signed Linux Vulkan build. The current memory
//! accounting qualifies one discrete AMD device with a real render node.
use rustix::fs::{Access, access};
use std::{fs, path::Path, time::Duration};

const GIB: u64 = 1 << 30;

pub(in crate::model) async fn supported() -> bool {
    let Some((total, free)) = memory() else {
        return false;
    };
    if total < 4 * GIB || free < 2 * GIB {
        return false;
    }
    let mut command = tokio::process::Command::new("/usr/bin/vulkaninfo");
    command.env_clear().kill_on_drop(true).arg("--summary");
    let Ok(Ok(out)) = tokio::time::timeout(Duration::from_secs(3), command.output()).await else {
        return false;
    };
    out.status.success() && std::str::from_utf8(&out.stdout).is_ok_and(discrete)
}

// Mesa may also report a software CPU device. llama.cpp skips it. Any
// second GPU makes device-to-budget matching ambiguous for this release.
fn discrete(summary: &str) -> bool {
    let mut found = false;
    for device in summary.split("\nGPU").skip(1) {
        let value = |field: &str| {
            device.lines().find_map(|line| {
                let (k, v) = line.split_once('=')?;
                (k.trim() == field).then_some(v.trim())
            })
        };
        if value("deviceType") == Some("PHYSICAL_DEVICE_TYPE_CPU") {
            continue;
        }
        if found
            || value("vendorID") != Some("0x1002")
            || value("deviceType") != Some("PHYSICAL_DEVICE_TYPE_DISCRETE_GPU")
            || !value("apiVersion").is_some_and(|v| v.starts_with("1.3.") || v.starts_with("1.4."))
        {
            return false;
        }
        found = true;
    }
    found
}

pub(in crate::model) fn memory() -> Option<(u64, u64)> {
    let mut cards = fs::read_dir("/sys/class/drm")
        .ok()?
        .flatten()
        .filter(|e| e.file_name().as_encoded_bytes().starts_with(b"renderD"));
    let entry = cards.next()?;
    let node = Path::new("/dev/dri").join(entry.file_name());
    if cards.next().is_some() || access(&node, Access::READ_OK | Access::WRITE_OK).is_err() {
        return None;
    }
    vram(&entry.path().join("device"))
}

fn vram(path: &Path) -> Option<(u64, u64)> {
    if fs::read_to_string(path.join("vendor")).ok()?.trim() != "0x1002" {
        return None;
    }
    let read = |file: &str| {
        fs::read_to_string(path.join(file))
            .ok()?
            .trim()
            .parse::<u64>()
            .ok()
    };
    let total = read("mem_info_vram_total")?;
    let used = read("mem_info_vram_used")?;
    Some((total, total.checked_sub(used)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_discrete_amd_device_and_optional_software_only() {
        let amd = "\nGPU0:\n apiVersion = 1.3.240\n vendorID = 0x1002\n deviceType = PHYSICAL_DEVICE_TYPE_DISCRETE_GPU\n";
        let cpu = "\nGPU1:\n deviceType = PHYSICAL_DEVICE_TYPE_CPU";
        assert!(discrete(amd));
        assert!(discrete(&format!("{amd}{cpu}")));
        assert!(!discrete(cpu));
        assert!(!discrete(&format!("{amd}{amd}")));
        assert!(!discrete(&amd.replace("DISCRETE", "INTEGRATED")));
        assert!(!discrete(&amd.replace("0x1002", "0x10de")));
        assert!(!discrete(&amd.replace("1.3.", "1.1.")));
    }
    #[test]
    fn vram_is_checked_and_live() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path();
        fs::write(path.join("vendor"), "0x1002\n").unwrap();
        fs::write(path.join("mem_info_vram_total"), "100\n").unwrap();
        assert_eq!(vram(path), None);
        fs::write(path.join("mem_info_vram_used"), "30\n").unwrap();
        assert_eq!(vram(path), Some((100, 70)));
        fs::write(path.join("mem_info_vram_used"), "101\n").unwrap();
        assert_eq!(vram(path), None);
    }
}
