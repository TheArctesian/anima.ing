//! `anima_bot_draft` (THR-295, TH233): a draft of a bot for the form New bot of Code. It checks
//! each field that the agent gives by the rules of the form (THR-293) and names each field that
//! the draft leaves out. It makes nothing and calls no root of the hub: only the person makes
//! the bot, from the form, which the card of the thread opens with the draft in it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::definition::{EventInput, PlaceInput, ProgramInput, ScheduleInput};
use crate::mcp::arguments::{json, object};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

/// The words that the agent passes on: where the draft is and who makes the bot.
const NEXT: &str = "Nothing is made. In Anima Code the draft shows as a card in this thread: \
                    tell the operator that \"Review in New bot\" opens the form with it, where \
                    the operator chooses what is missing and makes the bot. Do not make it \
                    with anima_bot_make unless the operator asks for that.";

/// At most this many characters of instructions (K1 `Bot.instructions`).
const MOST_INSTRUCTIONS: usize = 20_000;

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DraftInput {
    /// 1 to 32 lower-case letters, digits and hyphens, with a letter first.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// The agent program of each run. The form starts with `claude_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    program: Option<ProgramInput>,
    /// The ID of the hub project (`anima_projects_search`). Give it with `repositoryId`.
    #[serde(skip_serializing_if = "Option::is_none")]
    project_id: Option<String>,
    /// The ID of a repository of that project (`anima_project_get`).
    #[serde(skip_serializing_if = "Option::is_none")]
    repository_id: Option<String>,
    /// What each run does, as the operator said it: at most 20,000 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    instructions: Option<String>,
    /// A node and its folder. Leave it out for the hub or any device.
    #[serde(skip_serializing_if = "Option::is_none")]
    place: Option<PlaceInput>,
    /// True: the hub picks the machine of each run (THR-291). Not with `place`.
    #[serde(skip_serializing_if = "Option::is_none")]
    any_device: Option<bool>,
    /// When the bot starts a run by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    schedule: Option<ScheduleInput>,
    /// The events of GitHub that start a run. Leave it out to keep the form's choice.
    #[serde(skip_serializing_if = "Option::is_none")]
    events: Option<Vec<EventInput>>,
    /// How many workers one run may start.
    #[serde(skip_serializing_if = "Option::is_none")]
    workers: Option<i64>,
}

pub fn definition() -> Definition {
    Definition::new::<DraftInput>(
        "anima_bot_draft",
        Access::Read,
        Effect::Reads,
        "Drafts a bot of Code for the operator to review and make. Use it when the operator \
         asks you to make a bot. Give only what the operator said, and leave out each field \
         that the operator did not say: do not guess the repository or when it runs. It makes \
         nothing. In Anima Code the draft shows as a card with \"Review in New bot\", which \
         opens the form New bot with the draft in it; there the operator chooses the \
         repository from all repositories, when the bot runs and the rest, and makes it. A \
         wrong value is refused with its rule. Returns the draft and what it leaves out.",
    )
    .returns(&[
        ("draft", "object", "The fields that the draft gives."),
        (
            "missing",
            "array",
            "What the form still asks for: name, instructions, repository, trigger.",
        ),
        ("next", "string", "What to tell the operator."),
    ])
}

/// The draft as the card reads it, with what it leaves out.
///
/// # Errors
/// [`ToolError::Refused`] with the rule of each field that is wrong.
pub fn draft(input: &DraftInput) -> Result<Value, ToolError> {
    let wrong = wrong(input);
    if !wrong.is_empty() {
        return Err(ToolError::Refused(wrong.join(" ")));
    }
    Ok(Value::Object(object([
        ("draft", json(input)),
        ("missing", json(&missing(input))),
        ("next", json(&NEXT)),
    ])))
}

fn missing(input: &DraftInput) -> Vec<&'static str> {
    let blank = |text: &Option<String>| text.as_deref().is_none_or(|text| text.trim().is_empty());
    let triggered = input.schedule.is_some()
        || input
            .events
            .as_ref()
            .is_some_and(|events| !events.is_empty());
    [
        ("name", blank(&input.name)),
        ("instructions", blank(&input.instructions)),
        ("repository", blank(&input.repository_id)),
        ("trigger", !triggered),
    ]
    .into_iter()
    .filter_map(|(field, absent)| absent.then_some(field))
    .collect()
}

fn wrong(input: &DraftInput) -> Vec<String> {
    let mut wrong = Vec::new();
    if input
        .name
        .as_deref()
        .is_some_and(|name| !name.is_empty() && !named(name))
    {
        wrong.push(
            "name: 1 to 32 lower-case letters, digits and hyphens, with a letter first.".to_owned(),
        );
    }
    if let Some(problem) = input.instructions.as_deref().and_then(instructions_problem) {
        wrong.push(format!("instructions: {problem}"));
    }
    if input.repository_id.is_some() && input.project_id.is_none() {
        wrong.push("projectId: give it with repositoryId.".to_owned());
    }
    if input.place.is_some() && input.any_device == Some(true) {
        wrong.push("place: give place or anyDevice, not both.".to_owned());
    }
    if input
        .place
        .as_ref()
        .is_some_and(|place| place.device_id.trim().is_empty() || place.folder.trim().is_empty())
    {
        wrong.push("place: give the deviceId of a node and a folder that it offered.".to_owned());
    }
    if let Some(problem) = input.schedule.as_ref().and_then(schedule_problem) {
        wrong.push(format!("schedule: {problem}"));
    }
    if input.workers.is_some_and(|workers| workers < 0) {
        wrong.push("workers: 0 or more.".to_owned());
    }
    wrong
}

fn named(name: &str) -> bool {
    let mut letters = name.chars();
    name.len() <= 32
        && letters
            .next()
            .is_some_and(|first| first.is_ascii_lowercase())
        && letters
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-')
}

fn instructions_problem(text: &str) -> Option<&'static str> {
    if text.chars().count() > MOST_INSTRUCTIONS {
        return Some("at most 20,000 characters.");
    }
    let control = |letter: char| letter.is_control() && letter != '\n' && letter != '\t';
    text.chars()
        .any(control)
        .then_some("only line ends and tabs may be control characters.")
}

fn schedule_problem(schedule: &ScheduleInput) -> Option<&'static str> {
    if schedule.time_zone.trim().is_empty() {
        return Some("give an IANA time zone, such as Europe/Berlin.");
    }
    match (&schedule.time, schedule.every_hours) {
        (Some(_), Some(_)) => Some("give time and days, or everyHours: not both."),
        (None, None) => Some("give time and days, or everyHours."),
        (None, Some(hours)) if !(1..=168).contains(&hours) => Some("everyHours is 1 to 168."),
        (None, Some(_)) => schedule
            .days
            .is_some()
            .then_some("days go with time, not with everyHours."),
        (Some(time), None) if !clock(time) => Some("write the time as HH:MM, for example 09:00."),
        (Some(_), None) => schedule
            .days
            .as_ref()
            .is_none_or(Vec::is_empty)
            .then_some("give one day or more with time."),
    }
}

/// `HH:MM`, from 00:00 to 23:59.
fn clock(time: &str) -> bool {
    let Some((hours, minutes)) = time.split_once(':') else {
        return false;
    };
    let two = |part: &str| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit());
    two(hours) && two(minutes) && hours < "24" && minutes < "60"
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{DraftInput, draft};

    fn input(value: serde_json::Value) -> DraftInput {
        serde_json::from_value(value).expect("a draft")
    }

    #[test]
    fn thr_295_a_draft_names_what_it_leaves_out_and_keeps_what_it_gives() {
        let answer = draft(&input(
            json!({ "name": "nightly-tests", "instructions": "Fix the failing tests." }),
        ))
        .expect("a draft");
        assert_eq!(answer["missing"], json!(["repository", "trigger"]));
        assert_eq!(
            answer["draft"],
            json!({ "name": "nightly-tests", "instructions": "Fix the failing tests." })
        );
        let empty = draft(&input(json!({}))).expect("a draft");
        assert_eq!(
            empty["missing"],
            json!(["name", "instructions", "repository", "trigger"])
        );
        assert_eq!(empty["draft"], json!({}));
    }

    #[test]
    fn thr_295_a_schedule_or_an_event_is_a_trigger() {
        let scheduled = json!({ "schedule": { "time": "09:00", "days": ["MONDAY"], "timeZone": "Europe/Berlin" } });
        assert_eq!(
            draft(&input(scheduled)).expect("a draft")["missing"],
            json!(["name", "instructions", "repository"])
        );
        let mentioned = json!({ "events": ["MENTION"] });
        assert_eq!(
            draft(&input(mentioned)).expect("a draft")["missing"],
            json!(["name", "instructions", "repository"])
        );
        assert_eq!(
            draft(&input(json!({ "events": [] }))).expect("a draft")["missing"][3],
            "trigger"
        );
    }

    #[test]
    fn thr_295_a_wrong_value_is_refused_with_its_rule() {
        for wrong in [
            json!({ "name": "Nightly" }),
            json!({ "name": "a-name-that-is-longer-than-thirty-two" }),
            json!({ "instructions": "Run \u{7}" }),
            json!({ "repositoryId": "r" }),
            json!({ "anyDevice": true, "place": { "deviceId": "d", "folder": "/w" } }),
            json!({ "schedule": { "time": "9:00", "days": ["MONDAY"], "timeZone": "UTC" } }),
            json!({ "schedule": { "time": "24:00", "days": ["MONDAY"], "timeZone": "UTC" } }),
            json!({ "schedule": { "time": "09:00", "timeZone": "UTC" } }),
            json!({ "schedule": { "everyHours": 0, "timeZone": "UTC" } }),
            json!({ "schedule": { "everyHours": 6, "time": "09:00", "timeZone": "UTC" } }),
            json!({ "schedule": { "everyHours": 6, "timeZone": " " } }),
            json!({ "workers": -1 }),
        ] {
            assert!(draft(&input(wrong.clone())).is_err(), "{wrong}");
        }
        assert!(
            draft(&input(
                json!({ "schedule": { "everyHours": 168, "timeZone": "UTC" } })
            ))
            .is_ok()
        );
    }
}
