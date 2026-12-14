//! Reuse a successful baseline only for this model, placement and pressure band.
//! A changed network is measured again on every load.
use super::{GIB, planner::Plan};
use std::time::{Duration, Instant};
use uuid::Uuid;

pub(super) struct Baseline {
    copy: Uuid,
    layers: usize,
    deficit: u64,
    elapsed: Duration,
    taken: Instant,
}
impl Baseline {
    pub fn new(copy: Uuid, plan: Plan, elapsed: Duration) -> Self {
        Self {
            copy,
            layers: plan.local_layers,
            deficit: plan.deficit,
            elapsed,
            taken: Instant::now(),
        }
    }
    pub fn get(&self, copy: Uuid, plan: Plan) -> Option<Duration> {
        (self.copy == copy
            && self.layers == plan.local_layers
            && self.deficit.abs_diff(plan.deficit) < GIB / 2
            && self.taken.elapsed() < Duration::from_mins(10))
        .then_some(self.elapsed)
    }
}

// Stay local on close calls. A missing local plan cannot meet the resident minimum.
pub(super) fn wins(local: Option<Duration>, split: Duration) -> bool {
    local.is_none_or(|time| split < time.saturating_sub(time / 10))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressure_or_model_change_invalidates_old_samples() {
        let copy = Uuid::now_v7();
        let mut plan = Plan {
            local_layers: 9,
            peer_layers: 0,
            gpu: 14 * GIB,
            ram: 20 * GIB,
            remote: 0,
            deficit: GIB,
        };
        let time = Duration::from_secs(2);
        let old = Baseline::new(copy, plan, time);
        assert_eq!(old.get(copy, plan), Some(time));
        assert_eq!(old.get(Uuid::nil(), plan), None);
        plan.deficit += GIB;
        assert_eq!(old.get(copy, plan), None);
    }
    #[test]
    fn require_a_material_measured_win_unless_local_is_infeasible() {
        let local = Some(Duration::from_secs(100));
        assert!(!wins(local, Duration::from_secs(101)));
        assert!(!wins(local, Duration::from_secs(90)));
        assert!(wins(local, Duration::from_secs(89)));
        assert!(wins(None, Duration::from_secs(120)));
    }
}
