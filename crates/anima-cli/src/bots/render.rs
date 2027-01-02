//! A bot as a record of the terminal. Each document selects its own fields, so the record reads
//! the JSON of the answer and shows the fields that it holds.

use serde::Serialize;
use serde_json::Value;

use crate::output::Table;

fn text(value: &Value) -> String {
    match value {
        Value::Null => "-".to_owned(),
        Value::String(text) => text.clone(),
        Value::Array(items) if items.is_empty() => "-".to_owned(),
        Value::Array(items) => items.iter().map(text).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

/// `hub`, `any device` or `<device> <folder>`.
fn place(place: &Value) -> String {
    match (&place["deviceId"], &place["folder"]) {
        (Value::String(device), Value::String(folder)) => format!("{device} {folder}"),
        _ if place["anyDevice"] == Value::Bool(true) => "any device".to_owned(),
        _ => "hub".to_owned(),
    }
}

fn schedule(schedule: &Value) -> String {
    if schedule.is_null() {
        return "-".to_owned();
    }
    let zone = text(&schedule["timeZone"]);
    match &schedule["everyHours"] {
        Value::Number(hours) => format!("every {hours} h ({zone})"),
        _ => format!(
            "{} at {} ({zone})",
            text(&schedule["days"]),
            text(&schedule["time"])
        ),
    }
}

fn state(bot: &Value) -> String {
    let state = text(&bot["state"]);
    match (&bot["pauseCause"], &bot["reason"]) {
        (Value::String(cause), _) => format!("{state} ({})", paused_by_hub(cause)),
        (_, Value::String(reason)) => format!("{state} ({reason})"),
        _ => state,
    }
}

/// Why the hub paused the bot (THR-297, THR-338). A newer hub can send a new word.
fn paused_by_hub(cause: &str) -> &str {
    match cause {
        "FAILURES" => "by the hub after 5 failures",
        "COMPUTER_OFF" => "by the hub, the computer was off for 7 days",
        other => other,
    }
}

fn terms(terms: &Value) -> String {
    if terms.is_null() {
        return "not confirmed".to_owned();
    }
    format!(
        "revision {} at {}",
        text(&terms["revision"]),
        text(&terms["confirmedAt"])
    )
}

fn askers(askers: &Value) -> String {
    let Some(askers) = askers.as_array() else {
        return "-".to_owned();
    };
    if askers.is_empty() {
        return "nobody".to_owned();
    }
    let shown: Vec<String> = (askers.iter())
        .map(|asker| match &asker["login"] {
            Value::String(login) => format!("{} ({login})", text(&asker["account"])),
            _ => text(&asker["account"]),
        })
        .collect();
    shown.join(", ")
}

/// The last failure is shown only for a bot that the hub paused after failures.
fn shown(bot: &Value, key: &str) -> bool {
    key != "pauseReason" || !bot[key].is_null()
}

/// The record of one bot. The instructions are shown only by `get`, which selects them.
pub fn bot<T: Serialize>(bot: &T) -> Table {
    let bot = serde_json::to_value(bot).unwrap_or_default();
    let mut table = Table::record();
    table.pair("Name", text(&bot["name"]));
    table.pair("ID", text(&bot["id"]));
    table.pair("Handle", text(&bot["handle"]));
    table.pair("Program", text(&bot["program"]));
    table.pair("Place", place(&bot["place"]));
    table.pair("State", state(&bot));
    table.pair("Revision", text(&bot["revision"]));
    table.pair("Terms", terms(&bot["terms"]));
    let optional = [
        ("Local model", "localModel"),
        ("Project", "projectId"),
        ("Repository", "repositoryId"),
        ("Account", "account"),
        ("Events", "events"),
        ("Workers", "workers"),
        ("Active run", "activeRun"),
        ("Skipped while paused", "skippedWhilePaused"),
        ("Last failure", "pauseReason"),
    ];
    for (label, key) in optional {
        if let Some(value) = bot.get(key).filter(|_| shown(&bot, key)) {
            table.pair(label, text(value));
        }
    }
    if let Some(value) = bot.get("schedule") {
        table.pair("Schedule", schedule(value));
    }
    if let Some(value) = bot.get("askers") {
        table.pair("Who may ask", askers(value));
    }
    if let Some(value) = bot.get("instructions") {
        table.pair("Instructions", text(value));
    }
    table
}

/// The list of bots, one to a row.
pub fn bots<T: Serialize>(bots: &[T]) -> Table {
    let mut table = Table::new(vec!["NAME", "STATE", "PROGRAM", "REVISION", "ID"]);
    for bot in bots {
        let bot = serde_json::to_value(bot).unwrap_or_default();
        table.row(vec![
            text(&bot["name"]).into(),
            state(&bot).into(),
            text(&bot["program"]).into(),
            text(&bot["revision"]).into(),
            text(&bot["id"]).into(),
        ]);
    }
    table
}

/// The GitHub account of a trigger: `<login> (<id>)`, or the ID alone. The login is data from
/// GitHub; the table cleans its control characters.
fn author(trigger: &Value) -> String {
    match (&trigger["authorLogin"], &trigger["author"]) {
        (Value::String(login), Value::String(id)) => format!("{login} ({id})"),
        (_, id) => text(id),
    }
}

/// The triggers of one page, newest first.
pub fn triggers<T: Serialize>(triggers: &[T]) -> Table {
    let mut table = Table::new(vec![
        "AT",
        "KIND",
        "REFERENCE",
        "OUTCOME",
        "REASON",
        "AUTHOR",
        "THREAD",
    ]);
    for trigger in triggers {
        let trigger = serde_json::to_value(trigger).unwrap_or_default();
        table.row(vec![
            text(&trigger["at"]).into(),
            text(&trigger["kind"]).into(),
            text(&trigger["reference"]).into(),
            text(&trigger["outcome"]).into(),
            text(&trigger["reason"]).into(),
            author(&trigger).into(),
            text(&trigger["thread"]).into(),
        ]);
    }
    table
}
