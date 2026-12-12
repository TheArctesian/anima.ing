//! The rate of a tree (THR-110, THR-201): a limit on the letters of a tree, on the letters of
//! one pair of threads and on the turns that agents cause in a tree, in one period, so that two
//! threads cannot answer each other without end. At the limit the tree waits for the person.

use std::collections::VecDeque;

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

/// The limits of the rate of a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    pub period: TimeDelta,
    pub tree_letters: usize,
    pub pair_letters: usize,
    pub tree_turns: usize,
}

/// The first limits: in ten minutes, 60 letters of a tree, 20 of one pair and 40 turns that
/// agents cause.
pub const RATE: Rate = Rate {
    period: TimeDelta::minutes(10),
    tree_letters: 60,
    pair_letters: 20,
    tree_turns: 40,
};

/// Which limit a tree met.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Over {
    #[error("the agents of this tree sent too many letters in ten minutes")]
    TreeLetters,
    #[error("two threads of this tree sent each other too many letters in ten minutes")]
    PairLetters,
    #[error("the agents of this tree caused too many turns in ten minutes")]
    TreeTurns,
}

#[derive(Clone, Copy, Debug)]
struct Event {
    at: DateTime<Utc>,
    root: Uuid,
    /// The two threads of a letter, the smaller ID first; none for a turn.
    pair: Option<(Uuid, Uuid)>,
}

/// The letters and the turns of each tree in the last period.
#[derive(Clone, Debug)]
pub struct Rates {
    rate: Rate,
    events: VecDeque<Event>,
}

impl Default for Rates {
    fn default() -> Self {
        Self::new(RATE)
    }
}

impl Rates {
    #[must_use]
    pub const fn new(rate: Rate) -> Self {
        Self {
            rate,
            events: VecDeque::new(),
        }
    }

    /// Counts a letter from `from` to `to` in the tree of `root` at `now`, or refuses it.
    ///
    /// # Errors
    /// [`Over`] when the tree or the pair is at its limit; the letter is not counted.
    pub fn letter(
        &mut self,
        root: Uuid,
        (from, to): (Uuid, Uuid),
        now: DateTime<Utc>,
    ) -> Result<(), Over> {
        self.forget_before(now);
        let pair = if from < to { (from, to) } else { (to, from) };
        let letters = self.letters(root);
        if letters.clone().count() >= self.rate.tree_letters {
            return Err(Over::TreeLetters);
        }
        if letters.filter(|event| event.pair == Some(pair)).count() >= self.rate.pair_letters {
            return Err(Over::PairLetters);
        }
        self.events.push_back(Event {
            at: now,
            root,
            pair: Some(pair),
        });
        Ok(())
    }

    /// Counts a turn that an agent caused in the tree of `root` at `now`, or refuses it.
    ///
    /// # Errors
    /// [`Over::TreeTurns`] when the tree is at its limit; the turn is not counted.
    pub fn turn(&mut self, root: Uuid, now: DateTime<Utc>) -> Result<(), Over> {
        self.forget_before(now);
        let turns = self
            .events
            .iter()
            .filter(|event| event.root == root && event.pair.is_none())
            .count();
        if turns >= self.rate.tree_turns {
            return Err(Over::TreeTurns);
        }
        self.events.push_back(Event {
            at: now,
            root,
            pair: None,
        });
        Ok(())
    }

    /// Forgets the counts of the tree of `root`: the person let it go on.
    pub fn release(&mut self, root: Uuid) {
        self.events.retain(|event| event.root != root);
    }

    fn letters(&self, root: Uuid) -> impl Iterator<Item = &Event> + Clone {
        self.events
            .iter()
            .filter(move |event| event.root == root && event.pair.is_some())
    }

    fn forget_before(&mut self, now: DateTime<Utc>) {
        while self
            .events
            .front()
            .is_some_and(|event| now - event.at >= self.rate.period)
        {
            self.events.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Over, Rate, Rates};
    use chrono::{DateTime, TimeDelta};
    use uuid::Uuid;

    const SMALL: Rate = Rate {
        period: TimeDelta::minutes(10),
        tree_letters: 3,
        pair_letters: 2,
        tree_turns: 2,
    };

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn thr_110_two_threads_that_answer_each_other_meet_the_limit_of_the_pair() {
        let mut rates = Rates::new(SMALL);
        let now = DateTime::UNIX_EPOCH;
        assert_eq!(rates.letter(id(1), (id(1), id(2)), now), Ok(()));
        assert_eq!(rates.letter(id(1), (id(2), id(1)), now), Ok(()));
        assert_eq!(
            rates.letter(id(1), (id(1), id(2)), now),
            Err(Over::PairLetters)
        );
        assert_eq!(rates.letter(id(1), (id(1), id(3)), now), Ok(()));
        assert_eq!(
            rates.letter(id(1), (id(1), id(4)), now),
            Err(Over::TreeLetters)
        );
        // A different tree has counts of its own.
        assert_eq!(rates.letter(id(9), (id(9), id(8)), now), Ok(()));
    }

    #[test]
    fn thr_110_the_turns_of_a_tree_have_a_limit_that_ends_with_the_period() {
        let mut rates = Rates::new(SMALL);
        let start = DateTime::UNIX_EPOCH;
        assert_eq!(rates.turn(id(1), start), Ok(()));
        assert_eq!(rates.turn(id(1), start), Ok(()));
        assert_eq!(
            rates.turn(id(1), start + TimeDelta::minutes(9)),
            Err(Over::TreeTurns)
        );
        assert_eq!(rates.turn(id(1), start + TimeDelta::minutes(10)), Ok(()));
    }

    #[test]
    fn thr_110_the_person_releases_a_tree() {
        let mut rates = Rates::new(SMALL);
        let now = DateTime::UNIX_EPOCH;
        rates.turn(id(1), now).expect("one");
        rates.turn(id(1), now).expect("two");
        rates.release(id(1));
        assert_eq!(rates.turn(id(1), now), Ok(()));
    }
}
