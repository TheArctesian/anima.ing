//! How much of each thing one test brings back, so that every thing gets its turn.
use std::collections::VecDeque;

use super::sample::Limits;

pub(super) const GIB: u64 = 1024 * 1024 * 1024;
/// A test brings back at most this much.
const TEST_LIMIT: u64 = 50 * GIB;
/// And of a thing that does not fit, about this much.
const SAMPLE: u64 = 5 * GIB;

pub(super) struct Shares {
    left: u64,
    /// What each thing after the present one needs: all of it, or a sample.
    needs: VecDeque<u64>,
    /// One thing, the first that needs it, may take half of the test. So a thing with large files
    /// also has its turn when there are many others.
    half: bool,
}

impl Shares {
    /// The sizes of the things in the order of their turns.
    pub fn new(sizes: impl Iterator<Item = Option<u64>>) -> Self {
        Self {
            left: TEST_LIMIT,
            needs: sizes
                .map(|size| size.unwrap_or(SAMPLE).min(SAMPLE))
                .collect(),
            half: true,
        }
    }

    /// The limits of the next thing. `room` is the free space for one thing at a time.
    pub fn next(&mut self, room: u64) -> Limits {
        self.needs.pop_front();
        let rest = self.left.saturating_sub(self.needs.iter().sum());
        let half = if self.half { self.left / 2 } else { 0 };
        let most = rest.max(self.equal()).max(half).min(room);
        Limits {
            enough: SAMPLE.min(most / 2),
            most,
        }
    }

    pub fn took(&mut self, bytes: u64) {
        self.half &= bytes <= self.equal();
        self.left = self.left.saturating_sub(bytes);
    }

    /// The same part for the present thing and each one after it.
    fn equal(&self) -> u64 {
        self.left / (self.needs.len() as u64 + 1)
    }
}
