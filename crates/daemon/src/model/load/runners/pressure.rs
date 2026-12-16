//! Use the hard memory controller when delegated. On a leaf where systemd
//! exposes only process accounting, retain the arena cap and check RSS too.
use super::{GIB, Scope};
use crate::model::{load::available, magnitude::cards};
use std::{path::Path, time::Duration};

pub(super) fn limit(group: &Path, ram: u64) -> Option<()> {
    for (file, cap) in [("memory.max", ram), ("memory.swap.max", 0)] {
        let path = group.join(file);
        if path.try_exists().ok()? {
            std::fs::write(&path, cap.to_string()).ok()?;
            if std::fs::read_to_string(path)
                .ok()?
                .trim()
                .parse::<u64>()
                .ok()?
                != cap
            {
                return None;
            }
        }
    }
    Some(())
}

pub(super) fn host(pid: i32) -> Option<u64> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    text.lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))?
        .split_whitespace()
        .next()?
        .parse::<u64>()
        .ok()?
        .checked_mul(1024)
}

pub(super) async fn used(pid: i32) -> Option<u64> {
    let mut command = tokio::process::Command::new("/usr/bin/nvidia-smi");
    command.env_clear().kill_on_drop(true).args([
        "--query-compute-apps=pid,used_memory",
        "--format=csv,noheader,nounits",
    ]);
    let result = tokio::time::timeout(Duration::from_secs(4), command.output())
        .await
        .ok()?
        .ok()?;
    if !result.status.success() {
        return None;
    }
    let text = String::from_utf8(result.stdout).ok()?;
    let mut used = 0u64;
    for row in text.lines() {
        let (process, memory) = row.split_once(',')?;
        if process.trim().parse::<i32>().ok()? == pid {
            used = used.checked_add(memory.trim().parse::<u64>().ok()?)?;
        }
    }
    used.checked_mul(1 << 20)
}

pub(super) async fn watch(pid: i32, scope: &Scope) {
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if host(pid).is_none_or(|b| b > scope.ram) || used(pid).await.is_none_or(|n| n > scope.gpu)
        {
            return;
        }
    }
}

fn fits(parts: &[(super::Memory, u64)], ram: Option<u64>, gpu: Option<u64>) -> bool {
    let Some((ram, gpu)) = ram.zip(gpu) else {
        return false;
    };
    let covers = |key, used| {
        parts
            .iter()
            .any(|&(memory, max)| memory == key && used > 0 && used <= max)
    };
    covers(super::Memory::Main, ram) && covers(super::Memory::Gpu(0), gpu)
}
pub(super) async fn within(pid: i32, parts: &[(super::Memory, u64)]) -> bool {
    fits(parts, host(pid), used(pid).await)
}

#[test]
fn growth_or_lost_device_stops_qualification() {
    use super::Memory;
    let limits = [(Memory::Gpu(0), 12), (Memory::Main, 24)];
    assert!(fits(&limits, Some(23), Some(11)));
    assert!(!fits(&limits, Some(23), Some(13)));
    assert!(!fits(&limits, Some(25), Some(11)));
    assert!(!fits(&limits, Some(21), None));
    assert!(!fits(&limits, Some(21), Some(0)));
}

fn unthrottled(text: &str) -> bool {
    let mut fields = text.trim().split(',').map(str::trim);
    matches!(
        (fields.next(), fields.next(), fields.next()),
        (Some("Not Active"), Some("Not Active"), None)
    )
}

// A slow, hot second engine cannot fairly compete with a cold first engine.
// Never write clock, thermal or power settings.
pub(super) async fn cool() -> Option<()> {
    let mut cmd = tokio::process::Command::new("/usr/bin/nvidia-smi");
    cmd.env_clear().kill_on_drop(true).args([
        "--query-gpu=clocks_event_reasons.sw_thermal_slowdown,clocks_event_reasons.hw_thermal_slowdown",
        "--format=csv,noheader,nounits",
    ]);
    let output = tokio::time::timeout(Duration::from_secs(4), cmd.output())
        .await
        .ok()?
        .ok()?;
    (output.status.success() && unthrottled(std::str::from_utf8(&output.stdout).ok()?))
        .then_some(())
}

#[test]
fn refuse_throttled_or_missing_telemetry() {
    assert!(unthrottled("Not Active, Not Active\n"));
    for s in [
        "Active, Not Active",
        "Not Active, Active",
        "Not Active, N/A",
        "",
    ] {
        assert!(!unthrottled(s));
    }
}

pub(super) async fn tight() {
    loop {
        tokio::time::sleep(Duration::from_secs(2)).await;
        if cool().await.is_none()
            || available().is_none_or(|m| m < 2 * GIB)
            || !matches!(cards().await.as_deref(),Some([(_,free)]) if *free>=GIB/2)
        {
            return;
        }
    }
}
