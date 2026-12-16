//! Bounded local observations, scoped to a copy and a particular trusted release.
//! No requests are replayed to collect samples. A daemon restart clears history.
use daemon_core::model_work::{cause::Cause, releases::Release};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
use uuid::Uuid;

struct Sample {
    workload: (Uuid, u8),
    release: Release,
    elapsed: Option<Duration>,
    at: Instant,
}

#[derive(Default)]
pub(in crate::model) struct History(VecDeque<Sample>);

impl History {
    pub(in crate::model) fn record(
        &mut self,
        (workload, release): ((Uuid, u8), &Release),
        result: Result<(), Cause>,
        elapsed: Duration,
    ) {
        let elapsed = match result {
            Ok(()) => Some(elapsed),
            Err(Cause::LoadCrash | Cause::StartFailed) => None,
            Err(_) => return,
        };
        if self.0.len() >= 64 {
            self.0.pop_front();
        }
        self.0.push_back(Sample {
            workload,
            release: release.clone(),
            elapsed,
            at: Instant::now(),
        });
    }

    // A running, empty router still saves a start. Switch only to a
    // proven release, never because an unmeasured backend sorted first.
    pub(in crate::model) fn replace(
        &self,
        workload: (Uuid, u8),
        current: &Release,
        other: &Release,
    ) -> bool {
        let recent = |r: &Release| {
            self.0.iter().rev().find(|s| {
                s.workload == workload
                    && s.release == *r
                    && s.at.elapsed() < Duration::from_mins(10)
            })
        };
        let Some(_) = recent(other).and_then(|s| s.elapsed) else {
            return false;
        };
        recent(current).is_some_and(|s| match s.elapsed {
            // A faster load alone never proves a faster generation.
            Some(_) => false,
            None => s.at.elapsed() < Duration::from_mins(5),
        })
    }

    // Stable ordering retains the hardware preference for unobserved releases.
    // A transient crash loses priority for five minutes. A recent success resets it.
    pub(in crate::model) fn rank(&self, workload: (Uuid, u8), choices: &mut [Release]) {
        let latest = |r: &Release| {
            self.0.iter().rev().find(|s| {
                s.workload == workload
                    && &s.release == r
                    && s.at.elapsed() < Duration::from_mins(10)
            })
        };
        let observed = choices
            .iter()
            .filter(|r| latest(r).is_some_and(|s| s.elapsed.is_some()))
            .count();
        choices.sort_by_key(|r| {
            let sample = latest(r);
            let failed = sample
                .is_some_and(|s| s.elapsed.is_none() && s.at.elapsed() < Duration::from_secs(300));
            let cost = if observed > 1 {
                sample.and_then(|s| s.elapsed).unwrap_or(Duration::MAX)
            } else {
                Duration::ZERO
            };
            (failed, cost)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daemon_core::model_work::names::{Backend, Runtime};
    #[test]
    fn comparisons_are_per_copy_and_ignore_pressure() {
        let release = |backend| Release {
            runtime: Runtime::LlamaServer,
            version: "b8100".into(),
            backend,
        };
        let mut h = History::default();
        let id = (Uuid::nil(), 75);
        let a = release(Backend::Cuda);
        let b = release(Backend::Vulkan);
        let ranked = |h: &History, id| {
            let mut choices = [a.clone(), b.clone()];
            h.rank(id, &mut choices);
            choices[0].backend
        };
        h.record((id, &a), Err(Cause::MemoryBusy), Duration::ZERO);
        assert_eq!(ranked(&h, id), a.backend);
        h.record((id, &a), Err(Cause::LoadCrash), Duration::ZERO);
        assert_eq!(ranked(&h, id), b.backend);
        assert_eq!(ranked(&h, (Uuid::from_u128(1), 75)), a.backend);
        h.record((id, &a), Ok(()), Duration::from_secs(10));
        h.record((id, &b), Ok(()), Duration::from_secs(5));
        assert_eq!(ranked(&h, id), b.backend);
        assert_eq!(ranked(&h, (id.0, 50)), a.backend);
        assert!(!h.replace(id, &a, &b));
        h.record((id, &a), Err(Cause::LoadCrash), Duration::ZERO);
        assert!(h.replace(id, &a, &b));
        assert!(!h.replace(id, &b, &a));
        h.record((id, &a), Ok(()), Duration::from_millis(5100));
        assert!(!h.replace(id, &a, &b));
        for sample in &mut h.0 {
            sample.at -= Duration::from_mins(11);
        }
        assert_eq!(ranked(&h, id), a.backend);
        assert!(!h.replace(id, &a, &b));
    }
}
