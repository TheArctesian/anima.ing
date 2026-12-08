//! Readiness the broker proved a short time ago, so that an idle offers poll does not run
//! `docker exec` in each running workspace every few seconds (OS3-R16).
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};
use uuid::Uuid;

/// How long a proof of a ready runner and its preview listeners stays usable.
pub(super) const FRESH_FOR: Duration = Duration::from_secs(20);

/// One workspace generation.
pub(super) type Generation = (Uuid, u64);

/// What the last full probe found: the runner answered, and these loopback ports listened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Proof {
    pub container: String,
    pub ports: Vec<u16>,
}

#[derive(Default)]
pub(super) struct Recent {
    proofs: BTreeMap<Generation, (Instant, Proof)>,
}

impl Recent {
    /// The proof of `generation` when it is younger than [`FRESH_FOR`] at `now`.
    pub(super) fn fresh(&self, generation: Generation, now: Instant) -> Option<Proof> {
        self.proofs
            .get(&generation)
            .filter(|(proved, _)| now.saturating_duration_since(*proved) < FRESH_FOR)
            .map(|(_, proof)| proof.clone())
    }

    pub(super) fn prove(&mut self, generation: Generation, proof: Proof, now: Instant) {
        self.proofs.insert(generation, (now, proof));
    }

    /// Forgets each generation that is not running now, so a stopped one is never offered.
    pub(super) fn keep_only(&mut self, running: &BTreeSet<Generation>) {
        self.proofs
            .retain(|generation, _| running.contains(generation));
    }
}

#[cfg(test)]
mod tests {
    use super::{FRESH_FOR, Proof, Recent};
    use std::{collections::BTreeSet, time::Duration};
    use uuid::Uuid;

    fn proof() -> Proof {
        Proof {
            container: "anima-workspace-x-1".into(),
            ports: vec![3000],
        }
    }

    #[test]
    fn os3_r16_a_proof_answers_polls_until_it_is_stale() {
        let start = std::time::Instant::now();
        let generation = (Uuid::from_u128(1), 1);
        let mut recent = Recent::default();
        assert_eq!(recent.fresh(generation, start), None, "nothing proved yet");
        recent.prove(generation, proof(), start);
        assert_eq!(
            recent.fresh(generation, start + Duration::from_secs(5)),
            Some(proof())
        );
        assert_eq!(
            recent.fresh(generation, start + FRESH_FOR),
            None,
            "probe again"
        );
        assert_eq!(
            recent.fresh((generation.0, 2), start),
            None,
            "another generation"
        );
    }

    #[test]
    fn os3_r16_a_generation_that_stopped_loses_its_proof_at_once() {
        let start = std::time::Instant::now();
        let (kept, stopped) = ((Uuid::from_u128(1), 1), (Uuid::from_u128(2), 1));
        let mut recent = Recent::default();
        recent.prove(kept, proof(), start);
        recent.prove(stopped, proof(), start);
        recent.keep_only(&BTreeSet::from([kept]));
        assert!(recent.fresh(kept, start).is_some());
        assert_eq!(recent.fresh(stopped, start), None);
    }
}
