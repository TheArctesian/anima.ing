//! The Linux hardware values (CAP-001, CAP-002, CAP-004).

use std::path::Path;

use daemon_core::hardware::parse::pci_vendor;
use daemon_core::hardware::power::{Power, Supply, from_supplies};
use daemon_core::hardware::{Facts, Hardware, KfdAccess, PowerSource, backends};
use daemon_core::inventory::Os;
use daemon_core::readings::{GpuVendor, linux};

use super::{cpu_features, free_disk_bytes};
use crate::readers::gpu::{self, Caller, Sources};

const DRM: &str = "/sys/class/drm";
const POWER_SUPPLIES: &str = "/sys/class/power_supply";
/// The Vulkan driver manifests. NixOS (and so Anima OS) keeps them under `/run/opengl-driver`.
const VULKAN_FOLDERS: [&str; 3] = [
    "/usr/share/vulkan/icd.d",
    "/etc/vulkan/icd.d",
    "/run/opengl-driver/share/vulkan/icd.d",
];

pub(super) async fn read() -> Option<Hardware> {
    let meminfo = tokio::fs::read("/proc/meminfo").await.ok()?;
    let memory = linux::memory(&meminfo)?.total_bytes;
    let vendors = pci_vendors().await;
    let facts = Facts {
        os: Os::Linux,
        apple_silicon: false,
        nvidia_driver: exists("/proc/driver/nvidia/version").await,
        kfd: kfd_access().await,
        vulkan_driver: vulkan_driver().await,
        vendors,
    };
    Some(Hardware {
        system_memory_bytes: memory,
        unified_memory_bytes: None,
        dedicated_memory_bytes: dedicated_memory(&facts.vendors).await,
        usable_memory: None,
        free_disk_bytes: free_disk_bytes(),
        cpu_features: cpu_features(),
        backends: backends(&facts),
        power_source: power().await.map(PowerSource::from),
        thermal_state: None,
        operator_active: None,
    })
}

async fn exists(path: &str) -> bool {
    tokio::fs::metadata(path).await.is_ok()
}

async fn pci_vendors() -> Vec<GpuVendor> {
    let mut found = Vec::new();
    let Ok(mut entries) = tokio::fs::read_dir(DRM).await else {
        return found;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let is_card = name
            .strip_prefix("card")
            .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()));
        if !is_card {
            continue;
        }
        let vendor = tokio::fs::read_to_string(entry.path().join("device/vendor")).await;
        if let Some(vendor) = vendor.ok().as_deref().and_then(pci_vendor)
            && !found.contains(&vendor)
        {
            found.push(vendor);
        }
    }
    found
}

async fn kfd_access() -> KfdAccess {
    use rustix::fs::{Access, access};
    if !exists("/dev/kfd").await {
        return KfdAccess::Missing;
    }
    if access("/dev/kfd", Access::READ_OK | Access::WRITE_OK).is_ok() {
        KfdAccess::Granted
    } else {
        KfdAccess::Denied
    }
}

async fn vulkan_driver() -> bool {
    for folder in VULKAN_FOLDERS {
        let Ok(mut entries) = tokio::fs::read_dir(folder).await else {
            continue;
        };
        while let Ok(Some(entry)) = entries.next_entry().await {
            if Path::new(&entry.file_name())
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                return true;
            }
        }
    }
    false
}

async fn dedicated_memory(vendors: &[GpuVendor]) -> Option<u64> {
    let sources = Sources {
        nvidia: vendors.contains(&GpuVendor::Nvidia),
        amd: vendors.contains(&GpuVendor::Amd),
        intel: false,
        apple: false,
    };
    if !(sources.nvidia || sources.amd) {
        return None;
    }
    let totals: Vec<u64> = gpu::read(sources, false, Caller::HardwareProbe)
        .await
        .iter()
        .filter_map(|found| found.vram.map(|vram| vram.total_bytes))
        .collect();
    (!totals.is_empty()).then(|| totals.iter().sum())
}

pub(super) async fn power() -> Option<Power> {
    supplies().await.map(|supplies| from_supplies(&supplies))
}

/// Empty for a computer whose kernel lists no power supplies; `None` when the list cannot be read.
async fn supplies() -> Option<Vec<Supply>> {
    let mut found = Vec::new();
    let mut entries = match tokio::fs::read_dir(POWER_SUPPLIES).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(found),
        Err(_) => return None,
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        let field = |name: &str| {
            let path = path.join(name);
            async move {
                tokio::fs::read_to_string(path)
                    .await
                    .map_or_default(|text| text.trim().to_owned())
            }
        };
        found.push(Supply {
            kind: field("type").await,
            scope: field("scope").await,
            status: field("status").await,
            capacity: field("capacity").await.parse().ok().filter(|p| *p <= 100),
        });
    }
    Some(found)
}
