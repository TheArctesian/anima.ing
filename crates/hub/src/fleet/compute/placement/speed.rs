//! Approximate serial decode traffic, independent of fit and admission. These
//! effective bandwidths are scenarios, never measured hardware specifications.
mod calibration;
use super::{
    Estimate, FitVerdict, Machine,
    machine::{gpu_backend, gpu_memory, share_of},
};
pub(crate) use calibration::{History, Sample};
use daemon_core::hardware::BackendName;

const GIB: u64 = 1 << 30;

#[derive(Clone, Debug, async_graphql::SimpleObject)]
pub(crate) struct ModelSpeed {
    pub low: f64,
    pub high: f64,
    pub basis: String,
}

#[derive(Clone, Copy)]
struct Tiers {
    gpu: u64,
    host: u64,
    bandwidth: f64,
    label: &'static str,
}

impl Tiers {
    fn of(machine: Machine<'_>) -> Self {
        let hw = machine.hardware;
        let share = |n| share_of(n, machine.memory_share);
        let Some(gpu) = gpu_backend(hw) else {
            return Self {
                gpu: 0,
                host: share(hw.system_memory_bytes),
                bandwidth: 1.0,
                label: "CPU",
            };
        };
        let unified = gpu == BackendName::Metal || hw.dedicated_memory_bytes.is_none();
        Self {
            gpu: share(gpu_memory(hw, gpu)),
            host: if unified {
                0
            } else {
                share(hw.system_memory_bytes)
            },
            bandwidth: if unified { 145.0 } else { 300.0 },
            label: if unified { "Unified memory" } else { "GPU" },
        }
    }
}

// Recognize an explicit total and active parameter pair such as 35B-A3B.
// Never infer sparsity from a family name or a standalone parameter count.
fn active(repository: &str) -> f64 {
    let name = repository.to_ascii_lowercase();
    let mut parts = name.split(['-', '_', '/']).peekable();
    while let Some(total) = parts.next() {
        let Some(active) = parts.peek().and_then(|part| part.strip_prefix('a')) else {
            continue;
        };
        let billions = |s: &str| s.strip_suffix('b')?.parse::<f64>().ok();
        if let (Some(n), Some(k)) = (billions(total), billions(active))
            && n.is_finite()
            && k > 0.0
            && k < n
        {
            return k / n;
        }
    }
    1.0
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Approximate bandwidth model, below petabyte sizes"
)]
fn gib(size: u64) -> f64 {
    size as f64 / GIB as f64
}

fn traffic(size: u64, ratio: f64, tiers: Tiers, cache: u64) -> Option<ModelSpeed> {
    if size == 0 {
        return None;
    }
    let gpu = size.min(tiers.gpu.saturating_sub(cache));
    let host = (size - gpu).min(tiers.host.saturating_sub(cache.saturating_sub(tiers.gpu)));
    let spill = size - gpu - host;
    let seconds = gib(gpu) / tiers.bandwidth + gib(host) / 32.0 + gib(spill) / 1.0;
    let kv_bandwidth = if tiers.gpu > 0 { tiers.bandwidth } else { 32.0 };
    let rate = 1.0 / (0.002 + ratio * seconds + gib(cache.saturating_sub(GIB)) / kv_bandwidth);
    let mut basis = tiers.label.to_owned();
    if gpu > 0 && host > 0 {
        basis.push_str(" + CPU");
    }
    if spill > 0 {
        basis.push_str(" + SSD spill assumed");
    }
    if ratio < 1.0 {
        basis.push_str(" · active parameters from model name");
    }
    Some(ModelSpeed {
        low: rate * 0.55,
        high: rate * 1.45,
        basis,
    })
}

pub(crate) fn reference(size: u64, repo: &str) -> Option<ModelSpeed> {
    traffic(
        size,
        active(repo),
        Tiers {
            gpu: u64::MAX,
            host: 0,
            bandwidth: 300.0,
            label: "Reference GPU · 300 GiB/s, all weights resident",
        },
        GIB,
    )
}

pub(crate) fn project(
    (size, repo): (u64, &str),
    samples: &[Sample],
    machine: Machine<'_>,
    fit: Option<&Estimate>,
) -> Option<ModelSpeed> {
    let cache = fit
        .and_then(|est| {
            let r = est.request;
            let context = match est.verdict {
                FitVerdict::ReducedContext {
                    largest_context, ..
                } => largest_context,
                _ => r.context_tokens,
            };
            let kv = r.kv.bytes_per_token().ok()?.checked_mul(context)?;
            r.overhead_bytes.checked_add(kv)
        })
        .unwrap_or(2 * GIB);
    let tiers = Tiers::of(machine);
    let mut estimate = traffic(size, active(repo), tiers, cache)?;
    calibration::adjust(&mut estimate, (size, repo), tiers, samples);
    Some(estimate)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn larger_models_longer_context_and_spill_slow_decode() {
        let gpu = Tiers {
            gpu: 12 * GIB,
            host: 8 * GIB,
            bandwidth: 300.0,
            label: "GPU",
        };
        let speed = |size, cache| traffic(size, 1.0, gpu, cache).unwrap().low;
        assert!(speed(4 * GIB, GIB) > speed(4 * GIB, 2 * GIB));
        assert!(speed(4 * GIB, GIB) > speed(12 * GIB, GIB));
        assert!(speed(12 * GIB, GIB) > speed(24 * GIB, GIB));
        assert!(reference(0, "").is_none());
        assert!(reference(u64::MAX, "").unwrap().high.is_finite());
    }
    #[test]
    fn only_explicit_moe_sizes_discount_traffic() {
        let dense = reference(12 * GIB, "org/35B").unwrap();
        let sparse = reference(12 * GIB, "org/Qwen4-35B-A3B-GGUF").unwrap();
        assert!(dense.high < sparse.low);
        assert_eq!(active("org/14B-A25B").to_bits(), 1.0_f64.to_bits());
    }
}
