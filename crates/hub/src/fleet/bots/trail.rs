//! What a change of a bot leaves behind: one audit entry and one event, in the transaction of
//! the change (LOG-004, LOG-005), with the actions of Section 6.15.1 of agent-threads.md. The
//! audit action of K3 is the nearest word (`create`, `update`, ...); `change.action` holds the
//! name of the table (`bot.make`, ...). No entry, no event and no message holds the
//! instructions, a login or any text of GitHub (THR-280, LOG-007). Pure.

use serde_json::{Value, json};

use super::model::{Bot, Definition, Place, Schedule, Terms, When};
use crate::fleet::events::{AuditAction, AuditTarget, Severity, Source, TrailEntry};

fn place(place: &Place) -> Value {
    match place {
        Place::Hub => json!("hub"),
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
