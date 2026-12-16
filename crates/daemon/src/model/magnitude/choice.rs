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
        "--query-gpu=memory.total,memory.free",
        "--format=csv,noheader,nounits",
    ]);
    let out = tokio::time::timeout(Duration::from_secs(4), command.output())
        .await
        .ok()?
        .ok()?;
    if !out.status.success() {
        return None;
    }
    std::str::from_utf8(&out.stdout)
        .ok()?
        .lines()
        .map(parse_gpu)
        .collect()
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
