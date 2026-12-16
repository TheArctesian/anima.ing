//! Comparable synthetic trials. A missing time never means a missing local option.
use super::{GIB, planner::Plan};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
use uuid::Uuid;

const TTL: Duration = Duration::from_mins(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Engine {
    Paged,
    Magnitude,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Snapshot {
    pub copy: Uuid,
    pub server: Uuid,
    pub share: u8,
    pub ram: u64,
    pub gpu: u64,
}

impl Snapshot {
    fn matches(self, other: Self) -> bool {
        self.copy == other.copy
            && self.server == other.server
            && self.share == other.share
            && self.ram.abs_diff(other.ram) < GIB / 2
            && self.gpu.abs_diff(other.gpu) < GIB / 2
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cost {
    // Cold startup includes any transfer and validation already performed.
    pub startup: Duration,
    pub request: Duration,
    pub first: Option<Duration>,
}

impl Cost {
    fn total(self) -> Duration {
        self.startup.saturating_add(self.request)
    }

    pub fn improves(self, local: Self) -> bool {
        let limit = local.total();
        self.total() < limit.saturating_sub(limit / 10)
            && self
                .first
                .zip(local.first)
                .is_some_and(|(new, old)| new <= old.saturating_add(old / 10))
    }
}

struct Reading {
    when: Instant,
    snapshot: Snapshot,
    engine: Engine,
    cost: Cost,
}

#[derive(Default)]
pub(super) struct History(VecDeque<Reading>);

impl History {
    pub fn remember(&mut self, key: (Snapshot, Engine), cost: Cost, now: Instant) {
        self.0.truncate(31);
        self.0.push_front(Reading {
            when: now,
            snapshot: key.0,
            engine: key.1,
            cost,
        });
    }

    pub fn get(&self, key: Snapshot, engine: Engine, now: Instant) -> Option<Cost> {
        self.0
            .iter()
            .find(|r| {
                r.engine == engine
                    && key.matches(r.snapshot)
                    && now
                        .checked_duration_since(r.when)
                        .is_some_and(|age| age < TTL)
            })
            .map(|r| r.cost)
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Local {
    pub engine: Engine,
    pub measured: Option<Cost>,
}

impl Local {
    // Magnitude is the existing spill default. Known local measurements supersede it.
    // Compare the best local cost, never just the llama.cpp baseline, with a peer.
    pub fn best(paged: Option<Self>, worker: Option<Self>) -> Option<Self> {
        match (paged, worker) {
            (Some(a), Some(b)) => match (a.measured, b.measured) {
                (Some(x), Some(y)) if x.improves(y) => Some(a),
                (Some(_), None) => Some(a),
                _ => Some(b),
            },
            _ => paged.or(worker),
        }
    }
}

// Choose one whole-layer alternative before probing the model. Minimize
// remaining paging and then competing peer memory. Never accept a change
// on the basis of this estimate alone when a local load is possible.
pub(super) fn challenger(plans: &[Plan]) -> Option<Plan> {
    plans
        .iter()
        .filter(|p| p.peer_layers > 0)
        .min_by_key(|p| (p.deficit, p.remote))
        .copied()
}

pub(super) fn wins(local: Option<Local>, split: Cost) -> bool {
    local.is_none_or(|l| l.measured.is_some_and(|base| split.improves(base)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cost(startup: u64, request: u64) -> Cost {
        Cost {
            startup: Duration::from_millis(startup),
            request: Duration::from_millis(request),
            first: Some(Duration::from_millis(100)),
        }
    }
    fn local(engine: Engine, measured: Option<Cost>) -> Local {
        Local { engine, measured }
    }

    #[test]
    fn v1_replay_no_split_on_an_unknown_or_failed_local_measurement() {
        let remote = cost(0, 10);
        for e in [Engine::Magnitude, Engine::Paged] {
            assert!(!wins(Some(local(e, None)), remote));
        }
        assert!(wins(None, remote));
    }

    #[test]
    fn v1_replay_magnitude_competes_before_the_split() {
        let paging = Some(local(Engine::Paged, Some(cost(0, 180))));
        let worker = Some(local(Engine::Magnitude, Some(cost(0, 100))));
        let best = Local::best(paging, worker);
        assert_eq!(best.unwrap().engine, Engine::Magnitude);
        assert!(!wins(best, cost(0, 120)));
        assert!(!wins(best, cost(0, 90)));
        assert!(wins(best, cost(0, 89)));
        assert!(!wins(best, cost(30, 70)));
        let slow_start = Cost {
            first: Some(Duration::from_millis(111)),
            ..cost(0, 80)
        };
        assert!(!wins(best, slow_start));
        assert_eq!(
            Local::best(paging, Some(local(Engine::Magnitude, Some(cost(120, 100)))))
                .unwrap()
                .engine,
            Engine::Paged
        );
    }

    #[test]
    fn v1_replay_stale_or_different_measurements_are_unknown() {
        let now = Instant::now();
        let key = Snapshot {
            copy: Uuid::nil(),
            server: Uuid::nil(),
            share: 70,
            ram: 15 * GIB,
            gpu: 11 * GIB,
        };
        let mut history = History::default();
        history.remember((key, Engine::Paged), cost(11, 10), now);
        assert_eq!(history.get(key, Engine::Paged, now), Some(cost(11, 10)));
        assert_eq!(history.get(key, Engine::Magnitude, now), None);
        assert_eq!(history.get(key, Engine::Paged, now + TTL), None);
        for changed in [
            Snapshot {
                copy: Uuid::from_u128(1),
                ..key
            },
            Snapshot {
                ram: key.ram - GIB,
                ..key
            },
            Snapshot { share: 69, ..key },
        ] {
            assert_eq!(history.get(changed, Engine::Paged, now), None);
        }
    }
}
