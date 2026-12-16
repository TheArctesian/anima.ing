//! One shared memory budget for the router and the optional SSD worker.
use super::{Ask, Loads, Memory, Usable};
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use daemon_core::model_work::{cause::Cause, names::Backend, router::Fit};
use daemon_core::model_work::{
    command::PARALLEL_SLOTS,
    memory::{Parts, keep::reservation},
    settings::ServerSettings,
};
use std::collections::BTreeMap;
const GIB: u64 = 1 << 30;

/// The usable memory of the node: the main memory times `share` (RTC-003).
#[must_use]
pub fn usable(share: f64) -> Usable {
    let total = main_memory().unwrap_or(0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a share from 0 to 1 of a memory size; the product is not negative and not larger than the size"
    )]
    let bytes = (total as f64 * share.clamp(0.0, 1.0)) as u64;
    BTreeMap::from([(Memory::Main, bytes)])
}

#[cfg(target_os = "linux")]
fn main_memory() -> Option<u64> {
    super::ram::read().map(|memory| memory.total)
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(in crate::model) fn available() -> Option<u64> {
    super::ram::read().map(|memory| memory.available)
}

#[cfg(not(target_os = "linux"))]
fn main_memory() -> Option<u64> {
    let output = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .ok()?;
    String::from_utf8(output.stdout).ok()?.trim().parse().ok()
}

impl Loads {
    pub(in crate::model) fn can_sample(&self) -> bool {
        self.copies.is_empty() && !self.lending.load(std::sync::atomic::Ordering::Acquire)
    }

    #[cfg_attr(
        not(all(target_os = "linux", target_arch = "x86_64")),
        expect(
            clippy::unused_async,
            clippy::unused_async_trait_impl,
            reason = "only Linux x86_64 awaits the live memory probe"
        )
    )]
    pub(super) async fn budget(&self, share: u8) -> Usable {
        let memory = usable(f64::from(share) / 100.0);
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        return self.live(memory, share).await;
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        memory
    }

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    async fn live(&self, mut memory: Usable, share: u8) -> Usable {
        let held = self.held();
        let reclaim = |m| super::reserved_on(&held, m);
        if let Some(cap) = memory.get_mut(&Memory::Main) {
            *cap = (*cap).min(
                super::available()
                    .unwrap_or(0)
                    .saturating_add(reclaim(Memory::Main)),
            );
        }
        if let Some(cards) = self.cards().await {
            for (i, (total, free)) in cards.into_iter().enumerate() {
                let Ok(index) = u8::try_from(i) else {
                    break;
                };
                let gpu = Memory::Gpu(index);
                let cap = total.saturating_mul(u64::from(share)) / 100;
                let headroom = total
                    .saturating_sub(3 * GIB)
                    .min(free.saturating_add(reclaim(gpu)).saturating_sub(GIB));
                memory.insert(gpu, cap.min(headroom));
            }
        }
        memory
    }

    #[cfg_attr(
        not(all(target_os = "linux", target_arch = "x86_64")),
        expect(
            clippy::unused_self,
            reason = "only Linux x86_64 checks the router's GPU map"
        )
    )]
    pub(super) fn placement(
        &self,
        ask: &Ask<'_>,
        (bytes, path): (u64, &std::path::Path),
        memory: &Usable,
    ) -> (u64, Parts) {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        let accelerated = self.cuda.contains_key(&ask.server)
            || (self.cuda.is_empty() && self.vulkan.contains(&ask.server));
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        let accelerated = false;
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        let cache = if accelerated {
            crate::model::magnitude::gguf::cache::bytes(
                path,
                ask.settings.context_tokens.unwrap_or(4096),
            )
        } else {
            0
        };
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        let cache = {
            let _ = path;
            0
        };
        place(
            (bytes, cache),
            ask.reserve_bytes,
            ask.settings,
            accelerated.then_some(memory),
        )
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
impl Loads {
    pub(in crate::model) fn vulkan_router(&mut self, server: uuid::Uuid) {
        self.vulkan.insert(server);
    }

    async fn cards(&self) -> Option<Vec<(u64, u64)>> {
        if !self.cuda.is_empty() {
            return crate::model::magnitude::cards().await;
        }
        if !self.vulkan.is_empty() {
            return crate::model::install::vulkan::memory().map(|card| vec![card]);
        }
        None
    }

    // Take the second reading after the previous worker was unloaded. Freeze
    // the margins in this copy so other loads do not alter its preset.
    pub(super) async fn with_fit(&self, mut node: super::OnNode) -> Result<super::OnNode, Cause> {
        if self.pool.tracks(node.held.copy)
            || node.settings.gpu_layers.is_some()
            || node.settings.gpu.is_some()
        {
            return Ok(node);
        }
        let backend =
            if self.pool.releases.contains(&node.server) && self.cuda.contains_key(&node.server) {
                Backend::Cuda
            } else if self.vulkan.contains(&node.server) {
                Backend::Vulkan
            } else {
                return Ok(node);
            };
        let cards = self.cards().await.unwrap_or_default();
        let margins = targets(&node.held.parts, &cards).ok_or(Cause::MemoryBusy)?;
        node.fit = Some(Fit { backend, margins });
        Ok(node)
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn targets(parts: &[(Memory, u64)], cards: &[(u64, u64)]) -> Option<Vec<(u8, u64)>> {
    let mut margins = Vec::new();
    for &(memory, budget) in parts {
        if let Memory::Gpu(i) = memory
            && budget > 0
        {
            let &(total, free) = cards.get(usize::from(i))?;
            let left = free.checked_sub(budget)?;
            if left < GIB || total.checked_sub(budget)? < 3 * GIB {
                return None;
            }
            margins.push((i, left.div_ceil(1 << 20)));
        }
    }
    margins.sort_unstable();
    Some(margins)
}

// Reserve at least 256 KiB/token per configured slot. Leave
// 1 GiB of host workspace. Explicit reservations can only increase the total.
fn place(
    (bytes, cache): (u64, u64),
    floor: Option<u64>,
    settings: &ServerSettings,
    cards: Option<&Usable>,
) -> (u64, Parts) {
    let context = u64::from(settings.context_tokens.unwrap_or(4096))
        * u64::from(PARALLEL_SLOTS)
        * (256 << 10);
    let context = context.max(cache);
    let gpu: Vec<_> = cards
        .into_iter()
        .flatten()
        .filter(|(m, _)| matches!(m, Memory::Gpu(_)))
        .collect();
    if gpu.is_empty() || settings.gpu_layers.is_some() || settings.gpu.is_some() {
        let needed = if settings.context_tokens.is_some() {
            bytes.saturating_add(context)
        } else {
            0
        };
        let total = reservation(bytes, floor, needed);
        return (total, vec![(Memory::Main, total)]);
    }
    let total = bytes
        .saturating_add(context)
        .saturating_add(GIB)
        .max(floor.unwrap_or(0));
    let capacity = gpu
        .iter()
        .fold(0_u64, |sum, (_, b)| sum.saturating_add(**b));
    let target = capacity.min(bytes.saturating_add(context));
    let mut parts = Vec::new();
    let mut host = total;
    for (&m, &cap) in gpu {
        let share = u128::from(cap) * u128::from(target) / u128::from(capacity.max(1));
        let n = u64::try_from(share).unwrap_or(0);
        if n > 0 {
            parts.push((m, n));
            host -= n;
        }
    }
    parts.push((Memory::Main, host));
    (total, parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combined_memory_and_context_growth() {
        let cards = Usable::from([(Memory::Main, 18 * GIB), (Memory::Gpu(0), 21 * GIB)]);
        let mut s = ServerSettings::default();
        let (total, parts) = place((29 * GIB, 0), None, &s, Some(&cards));
        assert_eq!(total, 31 * GIB);
        assert_eq!(
            parts,
            vec![(Memory::Gpu(0), 21 * GIB), (Memory::Main, 10 * GIB)]
        );
        assert_eq!(
            place((29 * GIB, 4 * GIB), None, &s, Some(&cards)).0,
            34 * GIB
        );
        s.context_tokens = Some(8192);
        assert_eq!(place((29 * GIB, 0), None, &s, Some(&cards)).0, 32 * GIB);
        assert_eq!(
            place((29 * GIB, 0), Some(42 * GIB), &s, Some(&cards)).0,
            42 * GIB
        );
        assert_eq!(place((29 * GIB, 0), None, &s, None).1.len(), 1);
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn targets_follow_the_reserved_ordinals_and_recheck_free_bytes() {
        let parts = [
            (Memory::Gpu(2), 11 * GIB),
            (Memory::Main, 2 * GIB),
            (Memory::Gpu(0), 5 * GIB),
            (Memory::Gpu(1), 0),
        ];
        let mut cards = [(8 * GIB, 6 * GIB), (2 * GIB, GIB), (24 * GIB, 15 * GIB + 1)];
        assert_eq!(targets(&parts, &cards), Some(vec![(0, 1024), (2, 4097)]));
        assert!(targets(&parts, &cards[..2]).is_none());
        cards[2].1 = 11 * GIB;
        assert!(targets(&parts, &cards).is_none());
        assert_eq!(targets(&[(Memory::Main, GIB)], &[]), Some(vec![]));
    }
    #[test]
    fn uneven_cards_never_overcommit_or_drop_bytes() {
        let cards = Usable::from([(Memory::Gpu(0), 11 * GIB), (Memory::Gpu(1), 21 * GIB)]);
        let (total, parts) = place(
            (29 * GIB, 0),
            None,
            &ServerSettings::default(),
            Some(&cards),
        );
        assert_eq!(parts.iter().map(|(_, n)| n).sum::<u64>(), total);
        assert!(parts[0].1 <= 11 * GIB && parts[1].1 <= 21 * GIB);
    }
}
