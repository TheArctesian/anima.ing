//! Whether the program that shares folders agrees with the folder record.
use crate::{Result, known::Known};
use serde_json::Value;
use std::time::{Duration, Instant};

/// After a refusal it is asked again this often, also when nothing else happens.
const AGAIN: Duration = Duration::from_secs(15);

pub struct Agreement<F> {
    /// Tells that program to read the record, and waits until the shares are like it.
    follow: F,
    /// What it was told last.
    told: Vec<Known>,
    /// When it is asked again. `None` while it agrees.
    again: Option<Instant>,
    pub pause: Duration,
}

impl<F: FnMut() -> Result<()>> Agreement<F> {
    /// Nothing is agreed before the first `reach`.
    pub fn new(follow: F) -> Self {
        Self {
            follow,
            told: Vec::new(),
            again: Some(Instant::now()),
            pause: AGAIN,
        }
    }

    pub const fn holds(&self) -> bool {
        self.again.is_none()
    }

    /// How long nothing needs to be asked. `None` is for ever.
    pub fn rest(&self) -> Option<Duration> {
        let again = self.again?;
        Some(again.saturating_duration_since(Instant::now()))
    }

    /// Ask that program, whatever it said before. After a refusal nobody knows what is shared, so
    /// also the way back to an earlier name is told.
    pub fn reach(&mut self, known: Vec<Known>) -> Result<()> {
        self.told = known;
        let agreed = (self.follow)();
        self.again = agreed.is_err().then(|| Instant::now() + self.pause);
        agreed
    }

    /// A caller hears of a folder that is removed or has another name only when the network agrees.
    /// Also after an error the record can have changed. A change of something else is not held up by
    /// an earlier refusal.
    pub fn after(&mut self, known: Vec<Known>, answered: Result<Value>) -> Result<Value> {
        let told = if known == self.told {
            Ok(())
        } else {
            self.reach(known)
        };
        answered.and_then(|answer| told.map(|()| answer))
    }
}
