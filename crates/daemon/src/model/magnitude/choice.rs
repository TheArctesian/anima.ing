//! A conservative first policy for one CUDA card. Keep in-memory copies on llama.cpp.
use super::{Budget, budget::CONTEXT, gguf};
use crate::model::load::{At, OnNode, available};
use daemon_core::model_work::{memory::Memory, settings::ServerSettings};
use std::time::Duration;

const GIB: u64 = 1 << 30;

pub(in crate::model) fn compatible(settings: &ServerSettings) -> bool {
    let defaults = ServerSettings::default();
    settings == &defaults
        || settings
            == &ServerSettings {
                context_tokens: Some(CONTEXT),
                ..defaults
            }
}

pub(super) struct Allocation {
    pub budget: Budget,
    pub ram: u64,
    pub gpu: u64,
}

// Reserve 3 GiB of the card for other uses, including existing allocations.
// Always leave at least 1 GiB free in addition to the separate KV allowance.
fn plan(bytes: u64, ram: u64, (total, free): (u64, u64), growth: u64) -> Option<Allocation> {
    let gpu = total.checked_sub(3 * GIB)?.min(free.checked_sub(GIB)?);
    let weights = ram.checked_sub(2 * GIB)?.checked_add(gpu)?;
    if bytes <= weights || ram < 4 * GIB {
        return None;
    }
    let budget = Budget::new(weights, gpu, growth).ok()?;
    Some(Allocation { budget, ram, gpu })
}

pub(in crate::model) async fn cards() -> Option<Vec<(u64, u64)>> {
    let mut command = tokio::process::Command::new("/usr/bin/nvidia-smi");
    command.env_clear().kill_on_drop(true).args([
        "--query-gpu=pci.bus_id,mig.mode.current,mig.mode.pending,compute_mode,compute_cap,memory.total,memory.free",
        "--format=csv,noheader,nounits",
    ]);
    let out = tokio::time::timeout(Duration::from_secs(4), command.output())
        .await
        .ok()?
        .ok()?;
    if !out.status.success() {
        return None;
    }
    inventory(std::str::from_utf8(&out.stdout).ok()?)
}

// The local CUDA router uses PCI_BUS_ID. Do not guess an ordinal when
// NVIDIA partitions a card, a board cannot run compute, or a row is unreadable.
fn inventory(text: &str) -> Option<Vec<(u64, u64)>> {
    let mut cards = std::collections::BTreeMap::new();
    for row in text.lines() {
        let mut fields = row.splitn(6, ',').map(str::trim);
        let bus = pci(fields.next()?)?;
        let inactive = |s: &str| matches!(s, "Disabled" | "[N/A]" | "N/A");
        if !inactive(fields.next()?) || !inactive(fields.next()?) || fields.next()? != "Default" {
            return None;
        }
        // The pinned archive includes PTX from compute capability 5.0 up.
        let (major, minor) = fields.next()?.split_once('.')?;
        if major.parse::<u8>().ok()? < 5 || minor.parse::<u8>().ok()? > 9 {
            return None;
        }
        let memory = parse_gpu(fields.next()?)?;
        if memory.0 == 0 || cards.insert(bus, memory).is_some() || cards.len() > 16 {
            return None;
        }
    }
    (!cards.is_empty()).then(|| cards.into_values().collect())
}

fn pci(bus: &str) -> Option<(u32, u8, u8, u8)> {
    let (domain, rest) = bus.split_once(':')?;
    let (number, rest) = rest.split_once(':')?;
    let (device, function) = rest.split_once('.')?;
    let domain = u32::from_str_radix(domain, 16).ok()?;
    let byte = |s: &str| u8::from_str_radix(s, 16).ok();
    let (device, function) = (byte(device)?, byte(function)?);
    (device <= 31 && function <= 7).then_some((domain, byte(number)?, device, function))
}

fn parse_gpu(text: &str) -> Option<(u64, u64)> {
    let (total, free) = text.trim().split_once(',')?;
    let bytes = |s: &str| s.trim().parse::<u64>().ok()?.checked_mul(1 << 20);
    let (total, free) = (bytes(total)?, bytes(free)?);
    (free <= total).then_some((total, free))
}

// Preflight with the post-eviction budget. Startup repeats the check using
// actual free bytes after the old worker exits.
pub(in crate::model) fn spills(at: &At<'_>, node: &OnNode, bytes: u64) -> bool {
    let (Some(&ram), Some(&gpu)) = (at.usable.get(&Memory::Main), at.usable.get(&Memory::Gpu(0)))
    else {
        return false;
    };
    at.usable.len() == 2
        && node.projector.is_none()
        && compatible(&node.settings)
        && plan(
            bytes,
            ram,
            (gpu.saturating_add(3 * GIB), gpu.saturating_add(GIB)),
            gguf::cache::bytes(&node.model, CONTEXT),
        )
        .is_some()
        && gguf::sparse(&node.model)
}

pub(super) async fn choose(at: &At<'_>, node: &OnNode, bytes: u64) -> Option<Allocation> {
    if node.projector.is_some() || !compatible(&node.settings) {
        return None;
    }
    let ram = available()?.min(*at.usable.get(&Memory::Main)?);
    if bytes <= ram || !gguf::sparse(&node.model) {
        return None;
    }
    let devices = cards().await?;
    let &[(total, free)] = devices.as_slice() else {
        return None;
    };
    let budget = at.usable.get(&Memory::Gpu(0)).copied().unwrap_or(total);
    plan(
        bytes,
        ram,
        (total.min(budget.saturating_add(3 * GIB)), free),
        gguf::cache::bytes(&node.model, CONTEXT),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinals_follow_pci_and_reject_ambiguous_topologies() {
        let large = "00000000:65:00.0, [N/A], [N/A], Default, 8.6, 24564, 22811";
        let small = "00000000:02:00.0, Disabled, Disabled, Default, 7.5, 8192, 6800";
        let ordered = inventory(&format!("{large}\n{small}\n")).unwrap();
        assert_eq!(
            ordered,
            [(8192 << 20, 6800 << 20), (24564 << 20, 22811 << 20)]
        );
        assert!(inventory(&format!("{large}\n{large}")).is_none());
        assert!(inventory(&small.replacen("Disabled", "Enabled", 1)).is_none());
        assert!(inventory(&small.replace("Disabled, Default", "Enabled, Default")).is_none());
        assert!(inventory(&large.replace("Default", "Prohibited")).is_none());
        assert!(inventory(&large.replace("65", "invalid")).is_none());
        assert!(inventory(&large.replace("8.6", "3.5")).is_none());
        assert!(inventory("").is_none());
    }

    #[test]
    fn desktop_allocations_count_toward_headroom() {
        let (total, free) = parse_gpu("24564, 22811\n").unwrap();
        let gpu = plan(29 * GIB, 8 * GIB, (total, free), GIB).unwrap().gpu;
        assert_eq!(gpu, total - 3 * GIB);
        assert!(gpu >= 20 * GIB && gpu + GIB <= free);
        assert!(parse_gpu("24564, 22811\n24564, 22811").is_none());
        assert!(parse_gpu("24564, N/A").is_none());
        assert!(parse_gpu("100, 200").is_none());
    }

    #[test]
    fn resident_and_spilling_benchmark_cases() {
        assert!(plan(29 * GIB, 93 * GIB, (24 * GIB, 24 * GIB), GIB).is_none());
        assert!(plan(29 * GIB, 18 * GIB, (24 * GIB, 24 * GIB), GIB).is_none());
        let disk = plan(53 * GIB, 18 * GIB, (24 * GIB, 24 * GIB), GIB).unwrap();
        assert_eq!(disk.budget.weights, 37 * GIB);
        assert_eq!(disk.gpu, 21 * GIB);
        assert!(plan(53 * GIB, 18 * GIB, (4 * GIB, 4 * GIB), GIB).is_none());
        assert!(plan(53 * GIB, GIB, (24 * GIB, 24 * GIB), GIB).is_none());
        assert!(compatible(&ServerSettings::default()));
        assert!(!compatible(&ServerSettings {
            context_tokens: Some(8192),
            ..Default::default()
        }));
        assert!(!compatible(&ServerSettings {
            gpu: Some(1),
            ..Default::default()
        }));
    }
}
