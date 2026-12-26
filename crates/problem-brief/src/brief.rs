//! The brief, from the facts.

use chrono::{DateTime, Utc};
use redaction::redact_text;
use serde::Serialize;
use text_fence::one_line;

use crate::facts::{Change, Check, Device, Disk, Event, Facts, Peer, Series, State};
use crate::history::{History, Since, Trend, history, since, trend};
use crate::repeats::{Repeated, repeats};

/// The most characters of one text.
const TEXT_MOST: usize = 300;
const PROBLEMS_MOST: usize = 10;
const METRICS_MOST: usize = 30;
const DEVICES_MOST: usize = 20;
const CHANGES_MOST: usize = 40;
const EVENTS_MOST: usize = 30;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Brief {
    pub made_at: DateTime<Utc>,
    pub device_id: String,
    pub device: String,
    pub kind: String,
    pub os: String,
    pub state: State,
    pub silence: Option<Silence>,
    pub expected_offline_until: Option<DateTime<Utc>>,
    pub problems: Vec<CheckProblem>,
    /// The fullest disk, now.
    pub disk: Option<Disk>,
    pub metrics: Vec<Trend>,
    pub devices_down: usize,
    pub devices_counted: usize,
    /// More than half of the devices are Down: the network or the hub can be the cause (PRB-005).
    pub many_down: bool,
    pub other_problems: Vec<OtherProblem>,
    /// The devices with a check that depends on this device.
    pub dependents: Vec<Dependent>,
    pub changes: Vec<Repeated<Change>>,
    pub events: Vec<Repeated<Event>>,
    /// What the brief does not hold, one sentence each.
    pub gaps: Vec<String>,
}

/// The daemon of the device stopped sending.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Silence {
    pub last_sent: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckProblem {
    pub check: String,
    pub kind: String,
    pub state: State,
    pub since: Option<Since>,
    /// The newest message of the check.
    pub message: Option<String>,
    pub last_24_hours: History,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OtherProblem {
    pub device: String,
    pub state: State,
    pub checks: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Dependent {
    pub device: String,
    pub state: State,
}

/// The brief of the device of `facts` at `now`.
#[must_use]
pub fn brief(facts: Facts, now: DateTime<Utc>) -> Brief {
    let mut gaps: Vec<String> = facts.gaps.iter().map(|gap| tidy(gap)).collect();
    let (devices_down, devices_counted) = down(&facts.peers);
    let other_problems = other_problems(&facts.peers, &facts.device.id);
    let dependents = dependents(&facts.peers, &facts.device.id);
    let mut problems: Vec<CheckProblem> = facts.checks.iter().map(problem).collect();
    problems.sort_by_key(|problem| problem.state != State::Down);
    let changes = repeats(facts.changes.iter().map(tidy_change).collect());
    let events = repeats(facts.events.iter().map(tidy_event).collect());
    let metrics = metrics(&facts.metrics, &mut gaps);
    if facts.device.disk.is_none() {
        gaps.push("The hub has no disk space of this device: a disk can be full.".to_owned());
    }
    let Device {
        id,
        name,
        kind,
        os,
        state,
        silence,
        disk,
        expected_offline_until,
    } = facts.device;
    Brief {
        made_at: now,
        device_id: id,
        device: tidy(&name),
        kind: tidy(&kind),
        os: tidy(&os),
        state,
        silence: silence.map(|last_sent| Silence { last_sent }),
        expected_offline_until: expected_offline_until.filter(|until| *until > now),
        problems: first(problems, PROBLEMS_MOST, "problems", &mut gaps),
        disk: disk.map(|disk| Disk {
            mount: tidy(&disk.mount),
            ..disk
        }),
        metrics: first(metrics, METRICS_MOST, "metrics", &mut gaps),
        devices_down,
        devices_counted,
        many_down: devices_down >= 2 && devices_down * 2 > devices_counted,
        other_problems: first(
            other_problems,
            DEVICES_MOST,
            "other devices with a problem",
            &mut gaps,
        ),
        dependents: first(
            dependents,
            DEVICES_MOST,
            "devices that depend on this one",
            &mut gaps,
        ),
        changes: first(changes, CHANGES_MOST, "changes", &mut gaps),
        events: first(events, EVENTS_MOST, "events", &mut gaps),
        gaps,
    }
}

/// One line with no known secret, of at most [`TEXT_MOST`] characters. The hidden characters go
/// first, so that they cannot break a secret into parts that the redaction does not know.
fn tidy(text: &str) -> String {
    let line = redact_text(one_line(text).trim());
    if line.chars().count() <= TEXT_MOST {
        return line;
    }
    let kept: String = line.chars().take(TEXT_MOST).collect();
    format!("{kept}… (cut)")
}

/// The first `most` of `all`; a gap says how many were left out.
fn first<T>(mut all: Vec<T>, most: usize, what: &str, gaps: &mut Vec<String>) -> Vec<T> {
    let left_out = all.len().saturating_sub(most);
    if left_out > 0 {
        gaps.push(format!("{left_out} more {what} are not shown."));
        all.truncate(most);
    }
    all
}

fn problem(check: &Check) -> CheckProblem {
    CheckProblem {
        check: tidy(&check.name),
        kind: tidy(&check.kind),
        state: check.state,
        since: since(&check.beats),
        message: (check.beats.iter())
            .find_map(|beat| {
                beat.message
                    .as_deref()
                    .filter(|text| !text.trim().is_empty())
            })
            .map(tidy),
        last_24_hours: history(&check.beats),
    }
}

/// The devices that are Down, of those with a state that says so: a device that is Unknown or in
/// maintenance counts for neither.
fn down(peers: &[Peer]) -> (usize, usize) {
    let counted = peers
        .iter()
        .filter(|peer| !matches!(peer.state, State::Unknown | State::Maintenance));
    let down = counted.clone().filter(|peer| peer.state == State::Down);
    (down.count(), counted.count())
}

fn other_problems(peers: &[Peer], device: &str) -> Vec<OtherProblem> {
    let mut others: Vec<OtherProblem> = peers
        .iter()
        .filter(|peer| peer.id != device && peer.state.is_problem())
        .map(|peer| OtherProblem {
            device: tidy(&peer.name),
            state: peer.state,
            checks: (peer.checks.iter())
                .filter(|check| check.state.is_problem())
                .take(5)
                .map(|check| tidy(&check.name))
                .collect(),
        })
        .collect();
    others.sort_by_key(|other| other.state != State::Down);
    others
}

fn dependents(peers: &[Peer], device: &str) -> Vec<Dependent> {
    peers
        .iter()
        .filter(|peer| peer.id != device)
        .filter(|peer| {
            (peer.checks.iter()).any(|check| check.parent_device.as_deref() == Some(device))
        })
        .map(|peer| Dependent {
            device: tidy(&peer.name),
            state: peer.state,
        })
        .collect()
}

fn tidy_change(change: &Change) -> Change {
    Change {
        at: change.at,
        actor: tidy(&change.actor),
        action: tidy(&change.action),
        detail: tidy(&change.detail),
    }
}

fn tidy_event(event: &Event) -> Event {
    Event {
        at: event.at,
        severity: tidy(&event.severity),
        message: tidy(&event.message),
    }
}

/// The metrics that say something. One that was 0 for the whole day is only named in a gap.
fn metrics(series: &[Series], gaps: &mut Vec<String>) -> Vec<Trend> {
    let (idle, trends): (Vec<Trend>, Vec<Trend>) = series
        .iter()
        .filter_map(tidy_trend)
        .partition(|trend| trend.lowest == 0.0 && trend.highest == 0.0);
    if !idle.is_empty() {
        let names: Vec<String> = idle
            .iter()
            .map(|trend| {
                format!("{} {}", trend.name, trend.label)
                    .trim_end()
                    .to_owned()
            })
            .collect();
        gaps.push(tidy(&format!(
            "{} metrics were 0 for the whole day: {}",
            idle.len(),
            names.join(", ")
        )));
    }
    trends
}

fn tidy_trend(series: &Series) -> Option<Trend> {
    trend(series).map(|trend| Trend {
        name: tidy(&trend.name),
        label: tidy(&trend.label),
        unit: tidy(&trend.unit),
        ..trend
    })
}
