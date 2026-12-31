//! Reads the facts of a brief from the hub, through reads that exist.

use chrono::{DateTime, TimeDelta, Utc};
use problem_brief::{Beat, Change, Check, Event, Facts, Peer};

use super::documents::{BriefDevice, BriefPeers, brief_device, brief_peers};
use super::facts;
use crate::checks::read::documents::{CheckHeartbeats, check_heartbeats};
use crate::events::documents::{AuditList, EventList, audit_list, event_list};
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::paging::MAX_PAGE;

const BEATS_PAGE: i64 = 500;
/// 24 hours of a check that runs every 20 seconds is 9 pages.
const BEAT_PAGES: usize = 9;
const AUDIT_PAGES: usize = 15;
const PEER_PAGES: usize = 10;
/// The checks whose heartbeats are read; the brief shows no more.
const CHECKS_READ: usize = 11;

/// The facts of the device `id` at `now`. A read other than the device and the device list that
/// fails becomes a gap of the brief, so that a key with few permissions still gets one.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown device; the hub's refusal of the device or the list.
pub(crate) async fn collect(hub: &Hub, id: &str, now: DateTime<Utc>) -> Result<Facts, Failure> {
    let variables = brief_device::Variables { id: id.to_owned() };
    let device = hub
        .run::<BriefDevice>(variables)
        .await?
        .device
        .ok_or_else(|| Failure::NotFound {
            message: format!("No device has the ID {id}."),
            hint: Some(Hint::run("anima device list")),
        })?;
    let targets: Vec<&str> = std::iter::once(id)
        .chain(device.checks.iter().map(|check| check.id.as_str()))
        .collect();
    let week = now - TimeDelta::days(7);
    let (mut gaps, mut check_gaps, mut change_gaps) = (Vec::new(), Vec::new(), Vec::new());
    let (peers, checks, changes, events) = tokio::join!(
        peers(hub, &mut gaps),
        checks(hub, &device, now, &mut check_gaps),
        changes(hub, &targets, week, &mut change_gaps),
        events(hub, id, week),
    );
    let peers = peers?;
    gaps.append(&mut check_gaps);
    gaps.append(&mut change_gaps);
    let changes = or_gap(changes, "the audit log").unwrap_or_else(|gap| none(gap, &mut gaps));
    let events = or_gap(events, "the events").unwrap_or_else(|gap| none(gap, &mut gaps));
    Ok(Facts {
        device: facts::device(&device),
        checks,
        metrics: device.metrics.iter().filter_map(facts::series).collect(),
        peers,
        events,
        changes,
        gaps,
    })
}

fn or_gap<T>(read: Result<T, Failure>, what: &str) -> Result<T, String> {
    read.map_err(|failure| format!("The hub did not give {what}: {failure}"))
}

fn none<T>(gap: String, gaps: &mut Vec<String>) -> Vec<T> {
    gaps.push(gap);
    Vec::new()
}

async fn peers(hub: &Hub, gaps: &mut Vec<String>) -> Result<Vec<Peer>, Failure> {
    let (mut peers, mut after) = (Vec::new(), None);
    for _ in 0..PEER_PAGES {
        let variables = brief_peers::Variables {
            first: Some(MAX_PAGE),
            after,
        };
        let page = hub.run::<BriefPeers>(variables).await?.devices;
        peers.extend(page.edges.iter().map(|edge| facts::peer(&edge.node)));
        after = page
            .page_info
            .end_cursor
            .filter(|_| page.page_info.has_next_page);
        if after.is_none() {
            return Ok(peers);
        }
    }
    gaps.push(format!("Only the first {} devices were read.", peers.len()));
    Ok(peers)
}

/// The checks that are a problem now, each with its heartbeats of the last 24 hours.
async fn checks(
    hub: &Hub,
    device: &brief_device::BriefDeviceDevice,
    now: DateTime<Utc>,
    gaps: &mut Vec<String>,
) -> Vec<Check> {
    let mut checks = Vec::new();
    for check in &device.checks {
        let state = facts::check_state(&check.status);
        if check.paused || !state.is_problem() {
            continue;
        }
        let beats = if checks.len() < CHECKS_READ {
            let read = beats(hub, &check.id, now - TimeDelta::hours(24)).await;
            or_gap(read, &format!("the heartbeats of {}", check.name))
                .unwrap_or_else(|gap| none(gap, gaps))
        } else {
            Vec::new()
        };
        checks.push(Check {
            name: check.name.clone(),
            kind: facts::check_kind(&check.type_),
            state,
            beats,
        });
    }
    checks
}

async fn beats(hub: &Hub, check: &str, from: DateTime<Utc>) -> Result<Vec<Beat>, Failure> {
    let (mut beats, mut after) = (Vec::new(), None);
    for _ in 0..BEAT_PAGES {
        let variables = check_heartbeats::Variables {
            id: check.to_owned(),
            first: Some(BEATS_PAGE),
            after,
        };
        let Some(check) = hub.run::<CheckHeartbeats>(variables).await?.check else {
            break;
        };
        let page = check.heartbeats;
        let read = page.edges.len();
        let recent = page.edges.iter().filter_map(|edge| facts::beat(&edge.node));
        let before = beats.len();
        beats.extend(recent.filter(|beat| beat.at >= from));
        after = page
            .page_info
            .end_cursor
            .filter(|_| page.page_info.has_next_page);
        if after.is_none() || beats.len() - before < read {
            break;
        }
    }
    Ok(beats)
}

async fn events(hub: &Hub, device: &str, from: DateTime<Utc>) -> Result<Vec<Event>, Failure> {
    let variables = event_list::Variables {
        filter: Some(event_list::EventFilter {
            until: None,
            severity: None,
            source: None,
            device_id: Some(device.to_owned()),
            since: Some(facts::rfc3339(from)),
            text: None,
        }),
        first: Some(MAX_PAGE),
        after: None,
    };
    let page = hub.run::<EventList>(variables).await?.events;
    Ok((page.edges.iter())
        .filter_map(|edge| facts::event(&edge.node))
        .collect())
}

/// The audit entries since `from` about one of `targets`, the device first. The audit log has no
/// filter for a device, so each page is read until one is older than `from`.
async fn changes(
    hub: &Hub,
    targets: &[&str],
    from: DateTime<Utc>,
    gaps: &mut Vec<String>,
) -> Result<Vec<Change>, Failure> {
    let (mut changes, mut after): (Vec<Change>, Option<String>) = (Vec::new(), None);
    let mut oldest: Option<String> = None;
    for _ in 0..AUDIT_PAGES {
        let variables = audit_list::Variables {
            first: Some(MAX_PAGE),
            after,
            actor_kind: None,
        };
        let page = hub.run::<AuditList>(variables).await?.audit;
        let entries = page.edges.iter().map(|edge| &edge.node);
        changes.extend(entries.filter_map(|entry| facts::change(entry, targets, from)));
        oldest = page.edges.last().map(|edge| edge.node.at.clone());
        let done = oldest
            .as_deref()
            .is_none_or(|at| facts::is_before(at, from));
        after = page
            .page_info
            .end_cursor
            .filter(|_| page.page_info.has_next_page);
        if done || after.is_none() {
            return Ok(changes);
        }
    }
    let oldest = oldest.unwrap_or_default();
    gaps.push(format!(
        "The audit log is long: changes before {oldest} were not read."
    ));
    Ok(changes)
}
