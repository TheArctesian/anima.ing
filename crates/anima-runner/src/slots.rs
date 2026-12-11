//! The slots of the runner (K12 Sections 7.1 and 7.6): one run at a time in each, each with a run
//! user of its own. A slot whose clean-up failed stays closed until a restart.

use uuid::Uuid;

/// One slot, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Slot(u32);

impl Slot {
    /// The run user of the slot: `first_run` + the number of the slot (K12 Section 2.2).
    #[must_use]
    pub const fn user(self, first_run: u32) -> u32 {
        first_run + self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    Free,
    Busy(Uuid),
    Closed,
}

/// Each slot is busy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("each slot is busy")]
pub struct Full;

#[derive(Clone, Debug)]
pub struct Slots(Vec<Hold>);

impl Slots {
    #[must_use]
    pub fn new(count: u32) -> Self {
        Self(vec![Hold::Free; count as usize])
    }

    /// The lowest free slot for `run`.
    ///
    /// # Errors
    /// [`Full`] when no slot is free.
    pub fn take(&mut self, run: Uuid) -> Result<Slot, Full> {
        let at = self
            .0
            .iter()
            .position(|hold| *hold == Hold::Free)
            .ok_or(Full)?;
        self.0[at] = Hold::Busy(run);
        Ok(Slot(u32::try_from(at).map_err(|_| Full)?))
    }

    /// The slot of `run`, while it holds one.
    #[must_use]
    pub fn of(&self, run: Uuid) -> Option<Slot> {
        let at = self.0.iter().position(|hold| *hold == Hold::Busy(run))?;
        u32::try_from(at).ok().map(Slot)
    }

    /// Frees a slot after a clean-up that passed its checks.
    pub fn free(&mut self, slot: Slot) {
        self.set(slot, Hold::Free);
    }

    /// Closes a slot after a clean-up that failed a check.
    pub fn close(&mut self, slot: Slot) {
        self.set(slot, Hold::Closed);
    }

    /// The slots that `ready` names: each one that is not closed.
    #[must_use]
    pub fn open(&self) -> u32 {
        let open = self.0.iter().filter(|hold| **hold != Hold::Closed).count();
        u32::try_from(open).unwrap_or(u32::MAX)
    }

    fn set(&mut self, slot: Slot, hold: Hold) {
        if let Some(place) = self.0.get_mut(slot.0 as usize) {
            *place = hold;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k12_7_1_each_run_takes_the_lowest_free_slot_and_its_own_user() {
        let mut slots = Slots::new(2);
        let (first, second) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let a = slots.take(first).expect("a slot");
        let b = slots.take(second).expect("a slot");
        assert_eq!((a.user(10_100), b.user(10_100)), (10_100, 10_101));
        assert_eq!(slots.take(Uuid::from_u128(3)), Err(Full));
        assert_eq!(slots.of(second), Some(b));
        slots.free(a);
        assert_eq!(slots.take(Uuid::from_u128(3)), Ok(a));
    }

    #[test]
    fn k12_7_6_a_closed_slot_leaves_ready_and_is_never_taken() {
        let mut slots = Slots::new(2);
        let slot = slots.take(Uuid::from_u128(1)).expect("a slot");
        slots.close(slot);
        assert_eq!(slots.open(), 1);
        assert_eq!(slots.of(Uuid::from_u128(1)), None);
        let next = slots.take(Uuid::from_u128(2)).expect("the other slot");
        assert_ne!(next, slot);
        assert_eq!(slots.take(Uuid::from_u128(3)), Err(Full));
    }
}
