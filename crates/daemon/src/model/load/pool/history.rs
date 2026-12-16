//! Comparable synthetic trials. A missing time never means a missing local option.
use super::{GIB, PING, PROBE, planner::Plan};
use crate::model::load::Router;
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

    fn threshold(self) -> Duration {
        let limit = self.total();
        limit.saturating_sub(limit / 10)
    }

    pub fn improves(self, local: Self) -> bool {
        self.total() < local.threshold()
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
    cost: Option<Cost>,
}

#[derive(Default)]
pub(super) struct History(VecDeque<Reading>);

impl History {
    pub fn remember(&mut self, key: (Snapshot, Engine), cost: Cost, now: Instant) {
        self.record(key, Some(cost), now);
    }

    pub fn exclude_worker(&mut self, key: Snapshot, now: Instant) {
        self.record((key, Engine::Magnitude), None, now);
    }

    fn record(&mut self, key: (Snapshot, Engine), cost: Option<Cost>, now: Instant) {
        self.0.truncate(31);
        self.0.push_front(Reading {
            when: now,
            snapshot: key.0,
            engine: key.1,
            cost,
        });
    }

    pub fn get(&self, key: Snapshot, engine: Engine, now: Instant) -> Option<Cost> {
        self.latest(key, engine, now).and_then(|r| r.cost)
    }

    pub fn worker_excluded(&self, key: Snapshot, now: Instant) -> bool {
        self.latest(key, Engine::Magnitude, now)
            .is_some_and(|r| r.cost.is_none())
    }

    fn latest(&self, key: Snapshot, engine: Engine, now: Instant) -> Option<&Reading> {
        self.0.iter().find(|r| {
            r.engine == engine
                && key.matches(r.snapshot)
                && now
                    .checked_duration_since(r.when)
                    .is_some_and(|age| age < TTL)
        })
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

pub(super) struct Link {
    pub rtt: Duration,
    pub transfer: Duration,
    // Fresh samples backed by physical reads only.
    pub disk: Option<u64>,
}

impl Link {
    // Subtract the short echo and count bytes in both directions. No
    // positive slope means we cannot reject a trial on upload cost.
    fn upload_ns(&self, weights: u64) -> u128 {
        let elapsed = self.transfer.saturating_sub(self.rtt).as_nanos();
        elapsed.saturating_mul(u128::from(weights)) / (2 * (PROBE - PING) as u128)
    }

    // Rank only the peer alternatives. Model a full reread of the deficit
    // per token as a conservative proxy. Sparse access varies by prompt:
    // actual measured service still determines any win over a local engine.
    fn rank(&self, plan: &Plan, upload: u128) -> u128 {
        let Some(rate) = self.disk.filter(|&rate| rate > 0 && upload > 0) else {
            return 0;
        };
        let bytes = u128::from(plan.deficit) * u128::from(Router::TRIAL_TOKENS);
        upload.saturating_add(bytes * 1_000_000_000 / u128::from(rate))
    }

    pub fn challenger(&self, plans: &[Plan], local: Option<Local>) -> Option<Plan> {
        if local.is_some()
            && (self.rtt > Duration::from_millis(50) || self.transfer > Duration::from_millis(250))
        {
            return None;
        }
        let limit = local
            .and_then(|l| l.measured)
            .map(|c| c.threshold().as_nanos());
        plans
            .iter()
            .filter(|p| p.peer_layers > 0)
            .filter_map(|p| {
                // A split that enables a load has no local competitor. In
                // this case prefer the least paging even on a slow link.
                let upload = local.map_or(0, |_| self.upload_ns(p.upload));
                if limit.is_some_and(|n| upload >= n) {
                    return None;
                }
                Some(((self.rank(p, upload), p.deficit, p.remote), *p))
            })
            .min_by_key(|(score, _)| *score)
            .map(|(_, plan)| plan)
    }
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
