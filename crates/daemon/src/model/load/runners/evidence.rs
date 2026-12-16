//! Time the next request, including startup once. Only repeated matched wins
//! can displace the default. The cache contains timings, never executable paths.
use crate::model::folders;
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Duration};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(in crate::model::load) struct Trial {
    startup: Duration,
    samples: [(Duration, Duration); 8],
}
impl Trial {
    pub(in crate::model::load) fn new(
        startup: Duration,
        samples: Vec<(Duration, Duration)>,
    ) -> Option<Self> {
        let trial = Self {
            startup,
            samples: samples.try_into().ok()?,
        };
        trial.valid().then_some(trial)
    }

    fn valid(&self) -> bool {
        self.startup < Duration::from_mins(10)
            && !self.startup.is_zero()
            && self.samples.iter().all(|&(total, first)| {
                !first.is_zero() && first < total && total < Duration::from_secs(31)
            })
    }

    fn total(&self) -> Duration {
        let mut elapsed = self.samples.map(|(total, _)| total);
        elapsed.sort_unstable();
        self.startup + (elapsed[3] + elapsed[4]) / 2
    }
}

#[derive(Default, Serialize, Deserialize, Debug)]
pub(super) struct Results {
    pub base: Vec<Trial>,
    pub challenger: Vec<Trial>,
}

fn p95(runs: &[Trial]) -> Duration {
    let mut times: Vec<_> = runs
        .iter()
        .flat_map(|r| r.samples.iter().map(|s| s.1))
        .collect();
    times.sort_unstable();
    // Nearest rank over 24 samples.
    times[22]
}

impl Results {
    pub fn wins(&self) -> bool {
        let a = &self.base;
        let b = &self.challenger;
        if a.len() != 3 || b.len() != 3 || !a.iter().chain(b).all(Trial::valid) {
            return false;
        }
        let totals = |runs: &[Trial]| {
            let mut times: Vec<_> = runs.iter().map(Trial::total).collect();
            times.sort_unstable();
            times
        };
        let (x, y) = (totals(a), totals(b));
        y[1] * 10 < x[1] * 9 && y[2] < x[1] && x[0] > y[1] && p95(b) * 10 <= p95(a) * 11
    }
}

#[derive(Serialize, Deserialize)]
struct Record {
    id: String,
    at: u64,
    result: Option<Results>,
}

const FILE: &str = "runner-comparisons.json";
fn read(dir: &Path, now: u64) -> Vec<Record> {
    let bytes = folders::read_private(dir, "", FILE, 512 << 10).unwrap_or_default();
    let mut entries = serde_json::from_slice::<Vec<Record>>(&bytes).unwrap_or_default();
    entries.retain(|r| {
        now.checked_sub(r.at)
            .is_some_and(|age| age < if r.result.is_some() { 14 * 86400 } else { 600 })
    });
    entries.truncate(32);
    entries
}

pub(super) fn remember(dir: &Path, id: String, result: Option<Results>, now: u64) {
    let mut entries = read(dir, now);
    entries.retain(|r| r.id != id);
    entries.truncate(31);
    entries.insert(
        0,
        Record {
            id,
            at: now,
            result,
        },
    );
    if let Ok(data) = serde_json::to_vec(&entries)
        && folders::write_private(dir, "", FILE, &data).is_err()
    {
        tracing::warn!("Could not save local runner measurements");
    }
}

pub(super) fn decision(dir: &Path, id: &str, now: u64) -> Option<bool> {
    let record = read(dir, now).into_iter().find(|r| r.id == id)?;
    Some(record.result.is_some_and(|r| r.wins()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(start: u64, first: u64) -> Trial {
        Trial::new(
            Duration::from_millis(start),
            vec![(Duration::from_millis(500), Duration::from_millis(first)); 8],
        )
        .unwrap()
    }
    fn pair() -> Results {
        Results {
            base: vec![sample(500, 100); 3],
            challenger: vec![sample(300, 100); 3],
        }
    }
    #[test]
    fn same_model_requires_consistent_win_and_first_text_guard() {
        let mut evidence = pair();
        assert!(evidence.wins());
        evidence.challenger[2] = sample(501, 100);
        assert!(!evidence.wins());
        evidence.challenger = vec![sample(400, 100); 3];
        assert!(!evidence.wins());
        evidence.challenger = vec![sample(399, 111); 3];
        assert!(!evidence.wins());
        evidence.challenger = vec![sample(399, 110); 3];
        assert!(evidence.wins());
        evidence.base.pop();
        assert!(!evidence.wins());
    }
    #[test]
    fn cached_comparison_expires_and_failures_override_success() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path();
        remember(dir, "a".into(), Some(pair()), 100);
        assert_eq!(decision(dir, "a", 101), Some(true));
        assert_eq!(decision(dir, "a", 99), None);
        assert_eq!(decision(dir, "other", 101), None);
        assert_eq!(decision(dir, "a", 100 + 14 * 86400), None);
        remember(dir, "a".into(), None, 110);
        assert_eq!(decision(dir, "a", 111), Some(false));
        assert_eq!(decision(dir, "a", 710), None);
    }
}
