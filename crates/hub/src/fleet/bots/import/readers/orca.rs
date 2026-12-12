//! A bot package of Orca: `dev.orca.bot-sharing/bot.json` (schema version 1) and `SOUL.md`. Each
//! schedule gives one draft; the suggested events of GitHub that a bot can hold give one more.
//! The tools, the connectors, the names of their headers, the memory and the skills stay behind.

use serde_json::{Map, Value};

use super::{Outcome, not_of_this_source, other_keys};
use crate::fleet::bots::import::model::{Found, Skip, SourceFile};
use crate::fleet::bots::import::{MOST_DRAFTS, names, timing};
use crate::fleet::bots::model::{EventKind, Program};

const PACKAGE: &str = "dev.orca.bot-sharing/bot.json";
/// The keys of `bot.json` that come across, or that hold what does.
const ALLOWED: [&str; 6] = [
    "schemaVersion",
    "name",
    "purpose",
    "agentHint",
    "schedules",
    "eventSuggestions",
];

pub(super) fn read(files: &[SourceFile]) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    let mut soul = None;
    let mut package = None;
    for file in files {
        if names::file_name(&file.path) == "SOUL.md" {
            soul = Some(file.text.as_str());
        } else if file.path.ends_with(PACKAGE) {
            package = Some(file);
        } else {
            outcomes.push(not_of_this_source(file));
        }
    }
    if let Some(file) = package {
        outcomes.extend(bot(file, soul));
    }
    outcomes
}

fn text<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    object.get(key).and_then(Value::as_str)
}

/// The objects of the list `key`, at most [`MOST_DRAFTS`] of them: each gives a draft, or a part
/// of one, with the soul in it (TH224, finding 1).
fn list<'a>(object: &'a Map<String, Value>, key: &str) -> Vec<&'a Map<String, Value>> {
    let items = object.get(key).and_then(Value::as_array);
    (items.into_iter().flatten())
        .filter_map(Value::as_object)
        .take(MOST_DRAFTS)
        .collect()
}

fn bot(file: &SourceFile, soul: Option<&str>) -> Vec<Outcome> {
    let package = serde_json::from_str::<Value>(&file.text).ok();
    let Some(bot) = package.as_ref().and_then(Value::as_object) else {
        return vec![Err(Skip::new(&file.path, "the file is not valid JSON"))];
    };
    if bot.get("schemaVersion").and_then(Value::as_u64) != Some(1) {
        return vec![Err(Skip::new(
            &file.path,
            "not a bot package of schema version 1",
        ))];
    }
    let name = text(bot, "name").unwrap_or("orca");
    let base = soul.or_else(|| text(bot, "purpose")).unwrap_or_default();
    let left_out = other_keys(bot.keys().map(|key| Some(key.as_str())), &ALLOWED);
    let start = |part: &str, prompt: &str| {
        let mut found = Found::new(
            &file.path,
            &format!("{name}-{part}"),
            Program::ClaudeCode,
            join(base, prompt),
        );
        found.left_out.clone_from(&left_out);
        found
    };
    let mut outcomes: Vec<Outcome> = list(bot, "schedules")
        .into_iter()
        .map(|schedule| {
            let part = text(schedule, "name").unwrap_or("schedule");
            let mut found = start(part, text(schedule, "prompt").unwrap_or_default());
            timed(schedule, &mut found);
            Ok(found)
        })
        .collect();
    let mut events = start("events", "");
    for suggestion in list(bot, "eventSuggestions") {
        match event(suggestion) {
            Some(kind) => {
                events.events.push(kind);
                let prompt = text(suggestion, "prompt").unwrap_or_default();
                events.instructions = join(&events.instructions, prompt);
            }
            None => events.left_out.push(suggested(suggestion)),
        }
    }
    if !events.events.is_empty() || outcomes.is_empty() {
        if events.events.is_empty() {
            name.clone_into(&mut events.name);
        }
        outcomes.push(Ok(events));
    }
    outcomes
}

fn join(base: &str, prompt: &str) -> String {
    match (base.trim().is_empty(), prompt.trim().is_empty()) {
        (true, _) => prompt.to_owned(),
        (false, true) => base.to_owned(),
        (false, false) => format!("{base}\n\n{prompt}"),
    }
}

/// The schedule of an Orca schedule: its `rrule` (or `cron`) in its `timezone`, else UTC.
fn timed(schedule: &Map<String, Value>, found: &mut Found) {
    let zone = text(schedule, "timezone").map_or(Some("UTC".to_owned()), timing::zone);
    let Some(rule) = text(schedule, "rrule").or_else(|| text(schedule, "cron")) else {
        found.left_out.push("schedule".to_owned());
        return;
    };
    match zone.and_then(|zone| timing::schedule(rule, &zone)) {
        Some(when) => found.schedule = Some(when),
        None => found.left_out.push(timing::left_out(rule)),
    }
    if schedule.contains_key("results") {
        found.left_out.push("results".to_owned());
    }
}

/// The event of a bot that a suggested event of GitHub is, if one is.
fn event(suggestion: &Map<String, Value>) -> Option<EventKind> {
    if text(suggestion, "source") != Some("github") || suggestion.contains_key("textContains") {
        return None;
    }
    match text(suggestion, "event")? {
        "mentioned" => Some(EventKind::Mention),
        "ci_failed" => Some(EventKind::FailedWorkflowRun),
        "issue_opened" => Some(EventKind::IssueOpened),
        "pr_opened" | "pull_request_opened" => Some(EventKind::PullRequestOpened),
        _ => None,
    }
}

/// The entry of "Stays behind" for a suggested event that a bot cannot hold.
fn suggested(suggestion: &Map<String, Value>) -> String {
    let event = text(suggestion, "event").unwrap_or_default();
    format!("event {}", names::field(event))
}
