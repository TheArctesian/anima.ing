//! How long one erase may keep the only thread of the broker.
use crate::{Error, Result};
use std::time::{Duration, Instant};

/// Other requests and maintenance wait during an erase, and a caller gives up after some minutes.
pub const ERASE_TIME: Duration = Duration::from_mins(1);

#[derive(Clone, Copy)]
pub struct Budget {
    started: Instant,
    time: Duration,
}

impl Budget {
    pub fn new(time: Duration) -> Self {
        let started = Instant::now();
        Self { started, time }
    }

    /// The first half of the time, from the same start.
    pub fn half(self) -> Self {
        let time = self.time / 2;
        Self { time, ..self }
    }

    /// Ask this after a step and never before one, so that each request goes on a little.
    pub fn check(self) -> Result<()> {
        if self.started.elapsed() >= self.time {
            return Err(Error::Unfinished);
        }
        Ok(())
    }
}
