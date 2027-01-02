//! What a change of a bot leaves behind: one audit entry and one event, in the transaction of
//! the change (LOG-004, LOG-005), with the actions of Section 6.15.1 of agent-threads.md. The
//! audit action of K3 is the nearest word (`create`, `update`, ...); `change.action` holds the
//! name of the table (`bot.make`, ...). No entry, no event and no message holds the
//! instructions, a login or any text of GitHub (THR-280, LOG-007). Pure.

use std::net::{IpAddr, Ipv4Addr};

use serde_json::{Value, json};

use super::events::{Event, Verdict};
use super::model::{
    Bot, Definition, PauseCause, Place, Reason, Schedule, Terms, TriggerKind, TriggerOutcome, When,
};
use crate::fleet::events::{AuditAction, AuditTarget, ClientAddr, Severity, Source, TrailEntry};
use crate::ids::RepositoryId;

/// The address of an entry that the hub writes by itself, as the reader of the events and the
/// schedule do: no person and no address asked (LOG-014).
pub(in crate::fleet::bots) const HUB_CLIENT: ClientAddr =
    ClientAddr(IpAddr::V4(Ipv4Addr::LOCALHOST));

fn place(place: &Place) -> Value {
    match place {
        Place::Hub => json!("hub"),
        Place::AnyDevice => json!("any_device"),
        Place::Node { device, folder } => {
            json!({ "deviceId": device.to_string(), "folder": folder })
        }
    }
}

fn schedule(schedule: Option<&Schedule>) -> Value {
    let Some(schedule) = schedule else {
        return Value::Null;
    };
    match &schedule.when {
        When::At { time, days } => json!({
            "time": time,
            "days": days.iter().map(|day| day.as_str()).collect::<Vec<_>>(),
            "timeZone": schedule.time_zone,
        }),
        When::Every { hours } => json!({ "everyHours": hours, "timeZone": schedule.time_zone }),
    }
}

/// The fields of a definition that an entry may hold: each one but the instructions.
fn fields(definition: &Definition) -> serde_json::Map<String, Value> {
    let Value::Object(fields) = json!({
        "name": definition.name,
        "program": definition.program.as_str(),
        "projectId": definition.project.to_string(),
        "repositoryId": definition.repository.to_string(),
        "place": place(&definition.place),
        "accountId": definition.account.map(|account| account.to_string()),
        "schedule": schedule(definition.schedule.as_ref()),
        "events": definition.events.iter().map(|event| event.as_str()).collect::<Vec<_>>(),
        "workers": definition.workers,
    }) else {
        unreachable!("a JSON object literal");
    };
    fields
}

fn entry(
    bot: &Bot,
    (action, name): (AuditAction, &str),
    message: String,
    change: Value,
) -> TrailEntry {
    let mut change = change;
    if let Value::Object(map) = &mut change {
        map.insert("action".to_owned(), json!(name));
        map.insert("botId".to_owned(), json!(bot.id.to_string()));
    }
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message,
        action,
        target: AuditTarget::Bot(bot.id),
        change,
    }
}

/// `bot.make`: each field but the instructions.
#[must_use]
pub fn made(bot: &Bot) -> TrailEntry {
    let name = &bot.definition.name;
    let change = Value::Object(fields(&bot.definition));
    entry(
        bot,
        (AuditAction::Create, "bot.make"),
        format!("Bot {name} made."),
        change,
    )
}

/// `bot.change`: the names of the changed fields, the new values of each field but the
/// instructions, and the revision whose confirmation the change cleared (OD-THR142 C). A change
/// of the instructions shows only as the name `instructions`.
#[must_use]
pub fn changed(before: &Bot, after: &Bot) -> TrailEntry {
    let old = fields(&before.definition);
    let new = fields(&after.definition);
    let mut names: Vec<&str> = new
        .iter()
        .filter(|(key, value)| old.get(*key) != Some(*value))
        .map(|(key, _)| key.as_str())
        .collect();
    if before.definition.instructions != after.definition.instructions {
        names.push("instructions");
    }
    names.sort_unstable();
    let cleared = before.terms.as_ref().map(|terms| terms.revision);
    let mut change = new.clone();
    change.insert("changed".to_owned(), json!(names));
    change.insert("clearedTermsOf".to_owned(), json!(cleared));
    let message = format!("Bot {} changed.", after.definition.name);
    entry(
        after,
        (AuditAction::Update, "bot.change"),
        message,
        Value::Object(change),
    )
}

/// `bot.pause`.
#[must_use]
pub fn paused(bot: &Bot) -> TrailEntry {
    let message = format!("Bot {} paused.", bot.definition.name);
    entry(bot, (AuditAction::Pause, "bot.pause"), message, json!({}))
}

/// `bot.pause` by the hub itself, with its cause (THR-297, THR-338).
#[must_use]
pub fn paused_by_hub(bot: &Bot, cause: PauseCause) -> TrailEntry {
    let why = match cause {
        PauseCause::Failures => "its last runs failed",
        PauseCause::ComputerOff => "its computer was off for days",
    };
    let message = format!("Bot {} paused by the hub: {why}.", bot.definition.name);
    let change = json!({ "cause": cause.as_str() });
    entry(bot, (AuditAction::Pause, "bot.pause"), message, change)
}

/// `bot.resume`, with the count of the triggers that came during the pause (THR-279).
#[must_use]
pub fn resumed(bot: &Bot, skipped: i32) -> TrailEntry {
    let message = format!("Bot {} resumed.", bot.definition.name);
    let change = json!({ "skippedWhilePaused": skipped });
    entry(bot, (AuditAction::Resume, "bot.resume"), message, change)
}

/// `bot.stop`: the thread of the run and the count of workers that it ended.
#[must_use]
pub fn stopped(bot: &Bot, run: Option<uuid::Uuid>, workers: i32) -> TrailEntry {
    let message = format!("Bot {} stopped.", bot.definition.name);
    let change = json!({ "thread": run.map(|run| run.to_string()), "workersEnded": workers });
    entry(bot, (AuditAction::End, "bot.stop"), message, change)
}

/// `bot.delete`: the name.
#[must_use]
pub fn deleted(bot: &Bot) -> TrailEntry {
    let name = &bot.definition.name;
    let change = json!({ "name": name });
    entry(
        bot,
        (AuditAction::Delete, "bot.delete"),
        format!("Bot {name} deleted."),
        change,
    )
}

/// `bot.askers`: the account IDs added and removed, as digits; never a login.
#[must_use]
pub fn askers_set(bot: &Bot, (added, removed): (&[i64], &[i64])) -> TrailEntry {
    let digits = |ids: &[i64]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    let message = format!("Who may ask of bot {} changed.", bot.definition.name);
    let change = json!({ "added": digits(added), "removed": digits(removed) });
    entry(bot, (AuditAction::Update, "bot.askers"), message, change)
}

/// `bot.terms`: the revision, the program, the place and `hubLoad`. The actor of the entry,
/// also an API key or a declared agent, is the one who confirmed (OD-THR141 B).
#[must_use]
pub fn confirmed(bot: &Bot, terms: &Terms, hub_load: bool) -> TrailEntry {
    let message = format!("The terms of bot {} confirmed.", bot.definition.name);
    let change = json!({
        "revision": terms.revision,
        "program": terms.program.as_str(),
        "place": place(&terms.place),
        "hubLoad": hub_load,
    });
    entry(bot, (AuditAction::Accept, "bot.terms"), message, change)
}

const fn kind_words(kind: TriggerKind) -> &'static str {
    match kind {
        TriggerKind::Mention => "a mention",
        TriggerKind::Label => "a label",
        TriggerKind::FailedWorkflowRun => "a failed workflow run",
        TriggerKind::IssueOpened => "an opened issue",
        TriggerKind::PullRequestOpened => "an opened pull request",
        TriggerKind::Schedule => "a time of the schedule",
        TriggerKind::Manual => "a run by hand",
        TriggerKind::Workstream => "a workstream",
    }
}

/// `bot.trigger` of an event of GitHub (THR-280): the kind, the reference, the repository, the
/// author ID as digits (for a failed run, the account that started it), the outcome and the
/// reason. Never a login or a text of GitHub.
#[must_use]
pub(in crate::fleet::bots) fn triggered(
    bot: &Bot,
    event: &Event,
    repository: RepositoryId,
    verdict: Verdict,
) -> TrailEntry {
    let (outcome, reason) = verdict.trigger();
    let did = outcome_words(outcome);
    let message = format!(
        "Bot {}: {} on {} {did}.",
        bot.definition.name,
        kind_words(event.kind),
        event.reference
    );
    let change = json!({
        "kind": event.kind.as_str(),
        "reference": event.reference,
        "repositoryId": repository.to_string(),
        "author": event.asker.map(|id| id.to_string()),
        "outcome": outcome.as_str(),
        "reason": reason.as_str(),
        "thread": Value::Null,
    });
    entry(bot, (AuditAction::Read, "bot.trigger"), message, change)
}

/// `bot.trigger` of a time of the schedule (THR-266, THR-280): the kind, the reference (the time
/// in RFC 3339), the outcome and the reason. A time has no repository and no author. The same
/// entry records a pending time that the hub refused after 24 hours (THR-265).
#[must_use]
pub(in crate::fleet::bots) fn scheduled(
    bot: &Bot,
    reference: &str,
    verdict: (TriggerOutcome, Reason),
) -> TrailEntry {
    decided(bot, (TriggerKind::Schedule, reference), verdict)
}

/// The audit entry of a trigger of `kind` that the hub decided on by itself: a time of the
/// schedule, a run by hand, or an event that waited 24 hours or whose item changed (TH193).
pub(in crate::fleet::bots) fn decided(
    bot: &Bot,
    (kind, reference): (TriggerKind, &str),
    (outcome, reason): (TriggerOutcome, Reason),
) -> TrailEntry {
    let did = outcome_words(outcome);
    let message = format!(
        "Bot {}: {} at {reference} {did}.",
        bot.definition.name,
        kind_words(kind),
    );
    let change = json!({
        "kind": kind.as_str(),
        "reference": reference,
        "repositoryId": Value::Null,
        "author": Value::Null,
        "outcome": outcome.as_str(),
        "reason": reason.as_str(),
        "thread": Value::Null,
    });
    entry(bot, (AuditAction::Read, "bot.trigger"), message, change)
}

const fn outcome_words(outcome: TriggerOutcome) -> &'static str {
    match outcome {
        TriggerOutcome::Started => "started a run",
        TriggerOutcome::Waiting => "waits",
        TriggerOutcome::Skipped => "was skipped",
        TriggerOutcome::Refused => "was refused",
        TriggerOutcome::Missed => "was missed",
    }
}

/// `bot.run`: the thread (or the launch on a node), the place, the program and the trigger; never
/// the prompt or a text of GitHub (Section 6.15.1, THR-280).
#[must_use]
pub fn ran(bot: &Bot, run: uuid::Uuid, trigger: crate::ids::BotTriggerId) -> TrailEntry {
    let message = format!("Bot {} started a run.", bot.definition.name);
    let change = json!({
        "thread": run.to_string(),
        "place": place(&bot.definition.place),
        "program": bot.definition.program.as_str(),
        "trigger": trigger.to_string(),
    });
    entry(bot, (AuditAction::Start, "bot.run"), message, change)
}
