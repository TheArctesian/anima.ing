//! The Anima bot file (`anima.bot/1`, JSON), which `botExport` writes and an import reads: the
//! name, the program, the instructions, the schedule and the events of one bot. Never a sign-in,
//! the askers, the place or the repository (THR-292). The words are those of K1: `codex`,
//! `MONDAY`, `MENTION`.

use serde::Serialize;
use serde_json::{Map, Value};

use super::{Outcome, not_of_this_source, other_keys};
use crate::fleet::bots::import::model::{Found, Skip, SourceFile};
use crate::fleet::bots::import::{names, timing};
use crate::fleet::bots::model::{Definition, EventKind, Program, Schedule, Weekday, When};

/// The format of the file.
pub const FORMAT: &str = "anima.bot/1";
const ALLOWED: [&str; 6] = [
    "format",
    "name",
    "program",
    "instructions",
    "schedule",
    "events",
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct File<'a> {
    format: &'static str,
    name: &'a str,
    program: &'static str,
    instructions: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    schedule: Option<Timing<'a>>,
    events: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Timing<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    days: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    every_hours: Option<i32>,
    time_zone: &'a str,
}

fn timing(schedule: &Schedule) -> Timing<'_> {
    let (time, days, every_hours) = match &schedule.when {
        When::At { time, days } => {
            let days = days.iter().map(|day| day.as_str().to_ascii_uppercase());
            (Some(time.as_str()), Some(days.collect()), None)
        }
        When::Every { hours } => (None, None, Some(*hours)),
    };
    Timing {
        time,
        days,
        every_hours,
        time_zone: &schedule.time_zone,
    }
}

/// The Anima bot file of `definition`, as pretty JSON.
#[must_use]
pub fn export(definition: &Definition) -> String {
    let file = File {
        format: FORMAT,
        name: &definition.name,
        program: definition.program.as_str(),
        instructions: &definition.instructions,
        schedule: definition.schedule.as_ref().map(timing),
        events: (definition.events.iter())
            .map(|kind| kind.as_str().to_ascii_uppercase())
            .collect(),
    };
    serde_json::to_string_pretty(&file).unwrap_or_default()
}

pub(super) fn read(files: &[SourceFile]) -> Vec<Outcome> {
    files.iter().map(bot).collect()
}

fn text<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    object.get(key).and_then(Value::as_str)
}

fn bot(file: &SourceFile) -> Outcome {
    if !names::has_extension(&file.path, "json") {
        return not_of_this_source(file);
    }
    let value = serde_json::from_str::<Value>(&file.text).ok();
    let Some(bot) = value.as_ref().and_then(Value::as_object) else {
        return Err(Skip::new(&file.path, "the file is not valid JSON"));
    };
    if text(bot, "format") != Some(FORMAT) {
        return Err(Skip::new(&file.path, "not an Anima bot file (anima.bot/1)"));
    }
    let program = text(bot, "program").and_then(Program::parse);
    let Some(program) = program else {
        return Err(Skip::new(&file.path, "the file names no program of Anima"));
    };
    let name = text(bot, "name").unwrap_or("bot");
    let instructions = text(bot, "instructions").unwrap_or_default().to_owned();
    let mut found = Found::new(&file.path, name, program, instructions);
    found.left_out = other_keys(bot.keys().map(|key| Some(key.as_str())), &ALLOWED);
    let events = bot.get("events").and_then(Value::as_array);
    for word in events.into_iter().flatten().filter_map(Value::as_str) {
        match EventKind::parse(&word.to_ascii_lowercase()) {
            Some(kind) => found.events.push(kind),
            None => found.left_out.push("events".to_owned()),
        }
    }
    if let Some(schedule) = bot.get("schedule").filter(|value| !value.is_null()) {
        found.schedule = scheduled(schedule);
        if found.schedule.is_none() {
            found.left_out.push("schedule".to_owned());
        }
    }
    Ok(found)
}

/// The schedule of the file, when the schedule of a bot can hold it.
fn scheduled(value: &Value) -> Option<Schedule> {
    let zone = timing::zone(value.get("timeZone")?.as_str()?)?;
    let when = match (value.get("time"), value.get("everyHours")) {
        (Some(time), None) => {
            let time = time.as_str()?;
            let days = value.get("days")?.as_array()?;
            let days: Option<Vec<Weekday>> = (days.iter())
                .map(|day| Weekday::parse(&day.as_str()?.to_ascii_lowercase()))
                .collect();
            let words: Vec<&str> = (days?.iter()).map(|day| &day.as_str()[..3]).collect();
            let (hour, minute) = time.split_once(':')?;
            let clock = |part: &str| {
                (1..=2).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit())
            };
            if !(clock(hour) && clock(minute)) {
                return None;
            }
            format!("{minute} {hour} * * {}", words.join(","))
        }
        (None, Some(hours)) => format!("every {}h", hours.as_u64()?),
        _ => return None,
    };
    timing::schedule(&when, &zone)
}
