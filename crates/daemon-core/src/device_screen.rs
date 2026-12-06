//! Observation lifetime and frame admission shared by the hub and device (THR-221, K4 §13).

use std::{
    collections::HashSet,
    num::{NonZeroU16, NonZeroU32},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod avcc;
pub mod wire;

const OBSERVATION_LIFETIME: Duration = Duration::from_secs(30);
const INPUT_FRAME_AGE: Duration = Duration::from_secs(2);
const OBSERVATIONS_PER_STREAM: usize = 4096;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    Portrait,
    LandscapeLeft,
    PortraitUpsideDown,
    LandscapeRight,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Display {
    pub width: NonZeroU16,
    pub height: NonZeroU16,
    pub orientation: Orientation,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrameReference {
    pub observation: Uuid,
    pub generation: NonZeroU32,
    pub number: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenFrame {
    pub reference: FrameReference,
    pub display: Display,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Refused {
    #[error("the screen lease is no longer live")]
    LeaseEnded,
    #[error("the screen observation is no longer current")]
    ObservationEnded,
    #[error("the screen frame is no longer current")]
    FrameChanged,
}

#[derive(Debug)]
struct Observation {
    frame: ScreenFrame,
    first_seen: Instant,
    last_seen: Instant,
    invalidated: bool,
}

/// One screen stream. Start a fresh instance after validating a new lease generation.
#[derive(Debug)]
pub struct ScreenObservations {
    generation: NonZeroU32,
    latest: Option<Observation>,
    observed: HashSet<Uuid>,
}

impl ScreenObservations {
    #[must_use]
    pub fn new(generation: NonZeroU32) -> Self {
        Self {
            generation,
            latest: None,
            observed: HashSet::new(),
        }
    }

    /// Record metadata after the authenticated node provides a frame on this stream.
    /// The caller supplies its own monotonic receive time, never a time sent on the wire.
    ///
    /// # Errors
    ///
    /// Refuses the wrong generation, a replayed frame or a frame in an ended observation.
    pub fn observe(&mut self, frame: ScreenFrame, now: Instant) -> Result<(), Refused> {
        if frame.reference.generation != self.generation {
            return Err(Refused::LeaseEnded);
        }
        if let Some(latest) = &mut self.latest {
            if frame.reference.number <= latest.frame.reference.number || now < latest.last_seen {
                return Err(Refused::FrameChanged);
            }
            if frame.reference.observation == latest.frame.reference.observation {
                return latest.advance(frame, now);
            }
        }
        // An ID cannot become current a second time, even with a greater frame number.
        if self.observed.len() >= OBSERVATIONS_PER_STREAM
            || frame.reference.observation.is_nil()
            || !self.observed.insert(frame.reference.observation)
        {
            return Err(Refused::ObservationEnded);
        }
        self.latest = Some(Observation {
            frame,
            first_seen: now,
            last_seen: now,
            invalidated: false,
        });
        Ok(())
    }

    /// Check the current live generation from the lease owner, then the screen position.
    /// The caller must hold the lease fence across this check and acceptance of the input.
    ///
    /// # Errors
    ///
    /// Refuses an ended lease, an old observation or any frame other than the latest fresh frame.
    pub fn input_display(
        &self,
        live_generation: Option<NonZeroU32>,
        reference: FrameReference,
        now: Instant,
    ) -> Result<Display, Refused> {
        if live_generation != Some(self.generation) || reference.generation != self.generation {
            return Err(Refused::LeaseEnded);
        }
        let latest = self.latest.as_ref().ok_or(Refused::ObservationEnded)?;
        if reference.observation != latest.frame.reference.observation || latest.ended(now) {
            return Err(Refused::ObservationEnded);
        }
        if reference != latest.frame.reference
            || age(now, latest.last_seen).is_none_or(|elapsed| elapsed > INPUT_FRAME_AGE)
        {
            return Err(Refused::FrameChanged);
        }
        Ok(latest.frame.display)
    }
}

impl Observation {
    fn ended(&self, now: Instant) -> bool {
        self.invalidated
            || age(now, self.first_seen).is_none_or(|elapsed| elapsed >= OBSERVATION_LIFETIME)
    }

    fn advance(&mut self, frame: ScreenFrame, now: Instant) -> Result<(), Refused> {
        if self.ended(now) || frame.display != self.frame.display {
            self.invalidated = true;
            return Err(Refused::ObservationEnded);
        }
        self.frame = frame;
        self.last_seen = now;
        Ok(())
    }
}

fn age(now: Instant, since: Instant) -> Option<Duration> {
    now.checked_duration_since(since)
}

#[cfg(test)]
mod tests;
