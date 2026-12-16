//! On demand, once a day on a machine starting a managed router. The ordinary
//! inventory reader never performs a benchmark. No model bytes are read.
#[cfg(target_os = "linux")]
mod disk;

use super::Node;
use crate::model::folders;
use chrono::Utc;
use daemon_core::hardware::{PowerSource, ThermalState};
use daemon_core::wire::Bandwidth;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tokio::time::timeout;

const FILE: &str = "bandwidth.json";
const COPY: usize = 16 << 20;
const LIMIT: Duration = Duration::from_millis(500);

pub(in crate::model) fn cached(state: &Path) -> Option<Bandwidth> {
    if !state.join(FILE).is_file() {
        return None;
    }
    let bytes = folders::read_private(state, "", FILE, 512).ok()?;
    let sample: Bandwidth = serde_json::from_slice(&bytes).ok()?;
    sample.fresh(Utc::now().timestamp()).then_some(sample)
}

fn rate(bytes: u64, elapsed: Duration) -> Option<u64> {
    let numerator = u128::from(bytes) * 1_000_000_000;
    u64::try_from(numerator.checked_div(elapsed.as_nanos())?).ok()
}

fn memory(start: Instant) -> Option<u64> {
    let source = vec![0x5a_u8; COPY];
    let mut target = vec![0; COPY];
    // Touch both buffers before measuring so page faults are not timed.
    target.copy_from_slice(&source);
    std::hint::black_box(&target);
    let mut rates = [0; 3];
    for sample in &mut rates {
        if start.elapsed() > LIMIT {
            return None;
        }
        let before = Instant::now();
        target.copy_from_slice(std::hint::black_box(&source));
        std::hint::black_box(&target);
        *sample = rate(COPY as u64, before.elapsed())?;
    }
    rates.sort_unstable();
    Some(rates[1])
}

fn read(start: Instant, models: &Path, reserve: u64) -> Option<Bandwidth> {
    let memory_bytes_per_second = memory(start)?;
    #[cfg(target_os = "linux")]
    let recorded = disk::read(start, models, reserve);
    #[cfg(not(target_os = "linux"))]
    let recorded: Option<(u64, u64)> = {
        let _ = (models, reserve);
        None
    };
    let (disk_bytes_per_second, physical_read_bytes) = recorded.unzip();
    let sample = Bandwidth {
        measured_at: Utc::now().timestamp(),
        memory_bytes_per_second,
        disk_bytes_per_second,
        physical_read_bytes,
    };
    sample.fresh(sample.measured_at).then_some(sample)
}

async fn ready() -> Option<()> {
    use crate::readers::{Platform, hardware};
    let device = hardware(Platform::current()).await?;
    if device.power_source != Some(PowerSource::Mains)
        || device.thermal_state == Some(ThermalState::Throttled)
        || device.operator_active == Some(true)
        || device.system_memory_bytes < 2 << 30
    {
        return None;
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    if crate::model::load::available()? < 1 << 30 {
        return None;
    }
    #[cfg(target_os = "linux")]
    disk::quiet()?;
    #[cfg(target_os = "macos")]
    {
        let out = tokio::process::Command::new("/usr/sbin/sysctl")
            .args(["-n", "kern.memorystatus_vm_pressure_level"])
            .env_clear()
            .kill_on_drop(true)
            .output()
            .await
            .ok()?;
        if !out.status.success() || out.stdout.trim_ascii() != b"1" {
            return None;
        }
    }
    Some(())
}

impl Node {
    pub(super) async fn sample_if_idle(&self) {
        if !self.loads.permitted.load(Ordering::Acquire)
            || cached(&self.folders.state).is_some()
            || !self
                .servers
                .try_lock()
                .is_ok_and(|servers| servers.map.is_empty())
        {
            return;
        }
        let _ = timeout(LIMIT, self.sample()).await;
    }

    async fn sample(&self) -> Option<()> {
        let start = Instant::now();
        ready().await?;
        let loads = self.loads.loads.try_lock().ok()?;
        if !loads.can_sample() || !self.loads.permitted.load(Ordering::Acquire) {
            return None;
        }
        let models = self.folders.models.clone();
        let reserve = self.reserve;
        let sample = tokio::task::spawn_blocking(move || read(start, &models, reserve))
            .await
            .ok()??;
        let bytes = serde_json::to_vec(&sample).ok()?;
        folders::write_private(&self.folders.state, "", FILE, &bytes).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_expired_or_corrupt_measurement_does_not_survive() {
        let root = tempfile::tempdir().unwrap();
        let mut sample = Bandwidth {
            measured_at: Utc::now().timestamp(),
            memory_bytes_per_second: 12 << 30,
            disk_bytes_per_second: None,
            physical_read_bytes: None,
        };
        let write = |s| {
            folders::write_private(root.path(), "", FILE, &serde_json::to_vec(&s).unwrap())
                .unwrap();
        };
        write(sample);
        assert_eq!(cached(root.path()), Some(sample));
        sample.disk_bytes_per_second = Some(1 << 30);
        write(sample);
        assert_eq!(cached(root.path()), None);
        sample.physical_read_bytes = Some(8 << 20);
        write(sample);
        assert_eq!(cached(root.path()), Some(sample));
        sample.measured_at -= 86_400;
        write(sample);
        assert_eq!(cached(root.path()), None);
        folders::write_private(root.path(), "", FILE, b"{").unwrap();
        assert_eq!(cached(root.path()), None);
    }

    #[test]
    fn the_rate_has_bytes_per_second_units_and_a_bounded_sample() {
        assert_eq!(rate(8 << 20, Duration::from_millis(4)), Some(2_097_152_000));
        assert_eq!(rate(8 << 20, Duration::ZERO), None);
    }
}
