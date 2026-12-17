//! The figures of `ready.limits` (K12 Section 5.3): the memory and processors of the control group
//! of the runner, the memory and processors of the host, and the free space of its volume. The
//! parsers are pure; `read` is the I/O edge. The figures name no path.

#[cfg(target_os = "linux")]
use std::path::Path;

use anima_runner_channel::message::Limits;

const MIB: u64 = 1024 * 1024;

/// `memory.max`: `None` for `max`, else the bytes.
#[must_use]
pub fn memory_max(text: &str) -> Option<Option<u64>> {
    match text.trim() {
        "max" => Some(None),
        figure => figure.parse().ok().map(Some),
    }
}

/// `cpu.max` (`quota period`): `None` for `max`, else quota / period processors.
#[must_use]
pub fn cpu_max(text: &str) -> Option<Option<f64>> {
    let mut fields = text.split_whitespace();
    let quota = fields.next()?;
    let period: u32 = fields.next()?.parse().ok().filter(|period| *period > 0)?;
    if quota == "max" {
        return Some(None);
    }
    let quota: u32 = quota.parse().ok()?;
    Some(Some(f64::from(quota) / f64::from(period)))
}

/// `MemTotal` of `/proc/meminfo`, in bytes.
#[must_use]
pub fn host_memory(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    kib.checked_mul(1024)
}

/// What the runner measured, before it becomes [`Limits`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub memory_max: Option<u64>,
    pub cpu_max: Option<f64>,
    pub host_memory: u64,
    pub host_processors: u32,
    pub free_disk: u64,
}

/// The limits: an unlimited control group counts as the host.
#[must_use]
pub fn limits(measured: Measured) -> Limits {
    let memory = measured
        .memory_max
        .map_or(measured.host_memory, |max| max.min(measured.host_memory));
    let processors = measured
        .cpu_max
        .map_or(f64::from(measured.host_processors), |cpu| {
            cpu.min(f64::from(measured.host_processors))
        });
    Limits {
        memory_mib: memory / MIB,
        processors,
        host_memory_mib: measured.host_memory / MIB,
        host_processors: measured.host_processors,
        free_disk_mib: measured.free_disk / MIB,
    }
}

fn moved_much(old: f64, new: f64) -> bool {
    (new - old).abs() > old.abs() / 10.0
}

/// A change of more than 10 percent of a figure (K12 Section 5.3).
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "a figure in MiB is far below 2^52"
)]
pub fn moved(old: &Limits, new: &Limits) -> bool {
    moved_much(old.memory_mib as f64, new.memory_mib as f64)
        || moved_much(old.processors, new.processors)
        || moved_much(old.host_memory_mib as f64, new.host_memory_mib as f64)
        || moved_much(
            f64::from(old.host_processors),
            f64::from(new.host_processors),
        )
        || moved_much(old.free_disk_mib as f64, new.free_disk_mib as f64)
}

/// Reads the figures of this process: its control group, the host and `volume`.
///
/// # Errors
/// An I/O error of `/proc/meminfo` or of the volume. A missing control group file counts as
/// no limit.
#[cfg(target_os = "linux")]
pub fn read(volume: &Path) -> std::io::Result<Limits> {
    let cgroup = |name: &str| std::fs::read_to_string(Path::new("/sys/fs/cgroup").join(name)).ok();
    let meminfo = std::fs::read_to_string("/proc/meminfo")?;
    let host_memory = host_memory(&meminfo).ok_or(std::io::ErrorKind::InvalidData)?;
    let host_processors = std::thread::available_parallelism()
        .map_or(1, |count| u32::try_from(count.get()).unwrap_or(u32::MAX));
    let space = rustix::fs::statvfs(volume)?;
    Ok(limits(Measured {
        memory_max: cgroup("memory.max")
            .and_then(|text| memory_max(&text))
            .flatten(),
        cpu_max: cgroup("cpu.max").and_then(|text| cpu_max(&text)).flatten(),
        host_memory,
        host_processors,
        free_disk: space.f_bavail.saturating_mul(space.f_frsize),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k12_5_3_the_control_group_files_are_read_as_figures() {
        assert_eq!(memory_max("max\n"), Some(None));
        assert_eq!(memory_max("2147483648\n"), Some(Some(2_147_483_648)));
        assert_eq!(memory_max("lots"), None);
        assert_eq!(cpu_max("max 100000\n"), Some(None));
        assert_eq!(cpu_max("150000 100000\n"), Some(Some(1.5)));
        assert_eq!(cpu_max("100000 0"), None);
        assert_eq!(
            host_memory("MemFree: 1 kB\nMemTotal:  8007680 kB\n"),
            Some(8_007_680 * 1024)
        );
        assert_eq!(host_memory("MemTotal: many kB"), None);
    }

    #[test]
    fn k12_5_3_an_unlimited_group_counts_as_the_host() {
        let measured = Measured {
            memory_max: None,
            cpu_max: Some(1.0),
            host_memory: 8 * 1024 * MIB,
            host_processors: 4,
            free_disk: 18_000 * MIB,
        };
        let limits = limits(measured);
        assert_eq!((limits.memory_mib, limits.host_memory_mib), (8192, 8192));
        assert!((limits.processors - 1.0).abs() < f64::EPSILON);
        let capped = super::limits(Measured {
            memory_max: Some(2048 * MIB),
            cpu_max: None,
            ..measured
        });
        assert_eq!(capped.memory_mib, 2048);
        assert!((capped.processors - 4.0).abs() < f64::EPSILON);
    }

    #[test]
    fn k12_5_3_ready_goes_again_only_for_a_change_over_ten_percent() {
        let base = Limits {
            memory_mib: 2048,
            processors: 1.0,
            host_memory_mib: 7820,
            host_processors: 4,
            free_disk_mib: 18_000,
        };
        assert!(!moved(
            &base,
            &Limits {
                free_disk_mib: 17_000,
                ..base
            }
        ));
        assert!(moved(
            &base,
            &Limits {
                free_disk_mib: 15_000,
                ..base
            }
        ));
        assert!(moved(
            &base,
            &Limits {
                processors: 0.5,
                ..base
            }
        ));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn k12_5_3_this_host_gives_plausible_limits() {
        let limits = read(Path::new("/")).expect("the figures of this host");
        assert!(limits.plausible(), "{limits:?}");
    }
}
