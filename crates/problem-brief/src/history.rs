//! What a list of heartbeats or readings says.

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::facts::{Beat, Series};

/// When a problem started.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Since {
    pub at: DateTime<Utc>,
    /// The first heartbeat that was read is already a problem, so the start can be earlier.
    pub or_earlier: bool,
}

/// The heartbeats of the last 24 hours, counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub heartbeats: usize,
    /// Heartbeats that were Down or Degraded.
    pub with_problem: usize,
    /// How many times the check went from no problem to a problem.
    pub times_started: usize,
}

/// One metric over the last 24 hours.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Trend {
    pub name: String,
    pub label: String,
    pub unit: String,
    pub first: f64,
    pub last: f64,
    pub lowest: f64,
    pub highest: f64,
    pub last_at: DateTime<Utc>,
}

/// The oldest heartbeat of the problem that the newest one belongs to. `beats` is newest first.
pub fn since(beats: &[Beat]) -> Option<Since> {
    let run = beats.iter().take_while(|beat| beat.state.is_problem());
    let length = run.clone().count();
    run.last().map(|beat| Since {
        at: beat.at,
        or_earlier: length == beats.len(),
    })
}

pub fn history(beats: &[Beat]) -> History {
    let started = beats
        .windows(2)
        .filter(|pair| pair[0].state.is_problem() && !pair[1].state.is_problem())
        .count();
    History {
        heartbeats: beats.len(),
        with_problem: beats.iter().filter(|beat| beat.state.is_problem()).count(),
        times_started: started,
    }
}

/// `None` for a series with no reading.
pub fn trend(series: &Series) -> Option<Trend> {
    let oldest = series.readings.iter().min_by_key(|reading| reading.at)?;
    let newest = series.readings.iter().max_by_key(|reading| reading.at)?;
    let values = series.readings.iter().map(|reading| reading.value);
    Some(Trend {
        name: series.name.clone(),
        label: series.label.clone(),
        unit: series.unit.clone(),
        first: oldest.value,
        last: newest.value,
        lowest: values.clone().fold(f64::INFINITY, f64::min),
        highest: values.fold(f64::NEG_INFINITY, f64::max),
        last_at: newest.at,
    })
}
