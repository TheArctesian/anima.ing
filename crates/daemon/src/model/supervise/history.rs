//! Bounded local observations, scoped to a copy and a particular trusted release.
//! No requests are replayed to collect samples. A daemon restart clears history.
use daemon_core::model_work::{cause::Cause, releases::Release};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
use uuid::Uuid;

struct Sample {
    copy: Uuid,
    release: Release,
    elapsed: Option<Duration>,
    at: Instant,
}

#[derive(Default)]
pub(in crate::model) struct History(VecDeque<Sample>);

impl History {
    pub(in crate::model) fn record(
        &mut self,
        (copy, release): (Uuid, &Release),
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
            copy,
            release: release.clone(),
            elapsed,
            at: Instant::now(),
        });
    }

    // Stable ordering retains the hardware preference for unobserved releases.
    // A transient crash loses priority for five minutes. A recent success resets it.
    pub(in crate::model) fn rank(&self, copy: Uuid, choices: &mut [Release]) {
        let latest = |r: &Release| {
            self.0
                .iter()
                .rev()
                .find(|s| s.copy == copy && &s.release == r)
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
        let id = Uuid::nil();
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
        assert_eq!(ranked(&h, Uuid::from_u128(1)), a.backend);
        h.record((id, &a), Ok(()), Duration::from_secs(10));
        h.record((id, &b), Ok(()), Duration::from_secs(5));
        assert_eq!(ranked(&h, id), b.backend);
    }
}
