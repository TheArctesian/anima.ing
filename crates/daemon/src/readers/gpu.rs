//! The GPU readers: `nvidia-smi`, the `amdgpu` sysfs files, `intel_gpu_top -J` (MET-006,
//! MET-016).

use std::path::Path;
use std::time::Duration;

use daemon_core::readings::GpuReading;
use daemon_core::readings::gpu::{amd, intel, nvidia};

use super::command::FixedCommand;
use super::command::blocking::{self, Busy};

pub mod apple;

const NVIDIA_SMI: FixedCommand = FixedCommand {
    program: "nvidia-smi",
    args: &[
        "--query-gpu=index,name,utilization.gpu,memory.used,memory.total,temperature.gpu,power.draw",
        "--format=csv,noheader,nounits",
    ],
    limit: Duration::from_secs(2),
    keep_cut_output: false,
};

const INTEL_GPU_TOP: FixedCommand = FixedCommand {
    program: "intel_gpu_top",
    args: &["-J"],
    // It prints its first sample after a second and never ends (D-30: a 2 s limit).
    limit: Duration::from_millis(1500),
    keep_cut_output: true,
};

const DRM: &str = "/sys/class/drm";

const AMD_VENDOR: &str = "0x1002";

/// Less than the 2 seconds of the sampling, so that a hung sysfs file costs one sample.
const SYSFS_LIMIT: Duration = Duration::from_millis(1500);

static SAMPLING_AMD_BUSY: Busy = Busy::new(false);
static PROBE_AMD_BUSY: Busy = Busy::new(false);

/// The task that reads the GPUs. Each task has its own AMD job slot, so that an ordinary overlap
/// of the sampling and the hardware probe does not make one of them read no GPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Caller {
    Sampling,
    HardwareProbe,
}

impl Caller {
    fn amd_busy(self) -> &'static Busy {
        match self {
            Self::Sampling => &SAMPLING_AMD_BUSY,
            Self::HardwareProbe => &PROBE_AMD_BUSY,
        }
    }
}

/// Later samplings read only the sources that answered at discovery, so a computer without an
/// NVIDIA GPU does not start `nvidia-smi` every 2 seconds.
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per GPU vendor; a state machine would only rename them"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sources {
    pub nvidia: bool,
    pub amd: bool,
    pub intel: bool,
    pub apple: bool,
}

impl Sources {
    pub const ALL: Self = Self {
        nvidia: true,
        amd: true,
        intel: true,
        apple: true,
    };

    #[must_use]
    pub fn seen(found: &[GpuReading]) -> Self {
        use daemon_core::readings::GpuVendor::{Amd, Apple, Intel, Nvidia};
        let has = |vendor| found.iter().any(|gpu| gpu.vendor == vendor);
        Self {
            nvidia: has(Nvidia),
            amd: has(Amd),
            intel: has(Intel),
            apple: has(Apple),
        }
    }
}

pub async fn read(sources: Sources, macos: bool, caller: Caller) -> Vec<GpuReading> {
    let mut found = Vec::new();
    if macos {
        if sources.apple {
            found.extend(apple::read().await);
        }
        return found;
    }
    if sources.nvidia {
        found.extend(
            output(&NVIDIA_SMI)
                .await
                .map_or_default(|bytes| nvidia::gpus(&bytes)),
        );
    }
    if sources.amd {
        found.extend(
            blocking::within(caller.amd_busy(), SYSFS_LIMIT, || amd_cards(Path::new(DRM))).await,
        );
    }
    if sources.intel {
        found.extend(
            output(&INTEL_GPU_TOP)
                .await
                .and_then(|bytes| intel::gpu(&bytes)),
        );
    }
    found
}

async fn output(command: &FixedCommand) -> Option<Vec<u8>> {
    match command.run().await {
        Ok(bytes) => Some(bytes),
        Err(error) => {
            tracing::debug!(%error, "a GPU reader gave no reading");
            None
        }
    }
}

/// A card's index is its `cardN` number, so it does not move when another card appears or goes.
///
/// Blocking: `read` runs it as one job with a limit (see [`blocking::within`]).
#[must_use]
pub fn amd_cards(drm: &Path) -> Vec<GpuReading> {
    let Ok(entries) = std::fs::read_dir(drm) else {
        return Vec::new();
    };
    let mut cards: Vec<(u32, std::path::PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let number = name
                .strip_prefix("card")
                .filter(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|rest| rest.parse::<u32>().ok())?;
            Some((number, entry.path().join("device")))
        })
        .collect();
    cards.sort();
    let mut found = Vec::new();
    for (index, device) in cards {
        let vendor = std::fs::read_to_string(device.join("vendor")).unwrap_or_default();
        if vendor.trim() != AMD_VENDOR {
            continue;
        }
        let file = |name: &str| std::fs::read(device.join(name));
        let Ok(busy) = file("gpu_busy_percent") else {
            continue;
        };
        let used = file("mem_info_vram_used").unwrap_or_default();
        let total = file("mem_info_vram_total").unwrap_or_default();
        let name = std::fs::read_to_string(device.join("product_name")).unwrap_or_default();
        let files = amd::CardFiles {
            busy_percent: &busy,
            vram_used: &used,
            vram_total: &total,
            unified_memory: file("uma/carveout").is_ok(),
        };
        found.push(amd::card(index, name.trim(), files));
    }
    found
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Instant;

    use super::*;

    /// A job that gives 1 only when the job of the other task runs at the same time.
    fn meets(running: Arc<AtomicU32>) -> impl FnOnce() -> u32 + Send + 'static {
        move || {
            running.fetch_add(1, Ordering::SeqCst);
            let started = Instant::now();
            while running.load(Ordering::SeqCst) < 2 {
                if started.elapsed() > Duration::from_secs(1) {
                    return 0;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            1
        }
    }

    #[tokio::test]
    async fn met_006_the_sampling_and_the_hardware_probe_overlap_and_both_get_their_values() {
        let running = Arc::new(AtomicU32::new(0));
        let (sampling, probe) = tokio::join!(
            blocking::within(
                Caller::Sampling.amd_busy(),
                SYSFS_LIMIT,
                meets(running.clone())
            ),
            blocking::within(
                Caller::HardwareProbe.amd_busy(),
                SYSFS_LIMIT,
                meets(running)
            ),
        );
        assert_eq!((sampling, probe), (1, 1), "neither task reads no GPU");
    }
}
