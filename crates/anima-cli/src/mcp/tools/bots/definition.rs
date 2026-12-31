//! The input of `anima_bot_make` and `anima_bot_change`: the whole definition of a bot as K1
//! `BotInput` takes it (THR-262, THR-263). "Who may ask" is not here: only the person sets it
//! (THR-268, MCP-005).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::bots::definition::outdated;
use crate::bots::documents::{bot_change, bot_make};
use crate::mcp::arguments::{k1_input, present};
use crate::mcp::outcome::ToolError;

/// K1 `AgentThreadLaunchProgram`.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProgramInput {
    ClaudeCode,
    Codex,
}

/// K1 `BotWeekday`.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DayInput {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// K1 `BotEventKind`.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EventInput {
    Mention,
    Label,
    FailedWorkflowRun,
    IssueOpened,
    PullRequestOpened,
}

/// A node and its folder.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlaceInput {
    /// The node's device ID.
    pub(super) device_id: String,
    /// A folder that the node offered for this program and repository.
    pub(super) folder: String,
}

/// Give `time` and `days`, or `everyHours`: not both.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScheduleInput {
    /// A time of day, `HH:MM`, with `days`.
    pub(super) time: Option<String>,
    /// The days of `time`.
    pub(super) days: Option<Vec<DayInput>>,
    /// An interval of 1 to 168 hours, in place of `time`.
    pub(super) every_hours: Option<i64>,
    /// An IANA time zone, such as `Europe/Berlin`.
    pub(super) time_zone: String,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MakeInput {
    /// 1 to 32 lower-case letters, digits and hyphens, with a letter first.
    name: String,
    /// The agent program of each run.
    program: ProgramInput,
    /// A local runtime and model on a specific node, e.g. @ollama/demo:7b or @local/8080/demo. Tools stay supervised.
    local_model: Option<String>,
    /// The ID of the hub project.
    project_id: String,
    /// The ID of a repository of that project.
    repository_id: String,
    /// What each run does, as the operator wrote or approved it: at most 20,000 characters. It
    /// is not a secret.
    instructions: String,
    /// The node and folder of each run. Leave it out to run on the hub, or on any device.
    place: Option<PlaceInput>,
    /// True: the hub picks the machine of each run (THR-291). Not with `place`.
    any_device: Option<bool>,
    /// The ID of an account of `anima_code_accounts` that a run on the hub uses. Leave it out for
    /// the default of the program. Not with `place`.
    account: Option<String>,
    /// When the bot starts a run by itself. Needs this or `events`.
    schedule: Option<ScheduleInput>,
    /// The events of GitHub that start a run.
    #[serde(default)]
    events: Vec<EventInput>,
    /// How many workers one run may start (default 0).
    workers: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeInput {
    /// The bot's ID or exact name.
    pub bot: String,
    /// A new name.
    name: Option<String>,
    /// A new program.
    program: Option<ProgramInput>,
    /// A local runtime and model on a specific node, e.g. @lmstudio/demo.
    local_model: Option<String>,
    /// True to return to the program's default provider and full access.
    provider_default: Option<bool>,
    /// A different project.
    project_id: Option<String>,
    /// A different repository of the project.
    repository_id: Option<String>,
    /// New instructions: at most 20,000 characters. They are not a secret.
    instructions: Option<String>,
    /// A node and folder. To run on the hub, set `onHub` instead.
    place: Option<PlaceInput>,
    /// True to run on the hub.
    on_hub: Option<bool>,
    /// True: the hub picks the machine of each run (THR-291). Not with `place` or `onHub`.
    any_device: Option<bool>,
    /// The ID of an account of `anima_code_accounts` that a run on the hub uses.
    account: Option<String>,
    /// True to use the default account of the program again.
    default_account: Option<bool>,
    /// The new schedule; it replaces the old one.
    schedule: Option<ScheduleInput>,
    /// True to take the schedule away.
    no_schedule: Option<bool>,
    /// The events of GitHub that start a run; they replace the old list.
    events: Option<Vec<EventInput>>,
    /// How many workers one run may start.
    workers: Option<i64>,
}

/// The K1 input of `makeBot`.
///
/// # Errors
/// [`ToolError::Refused`] when a field does not fit K1.
pub fn make_variables(input: &MakeInput) -> Result<bot_make::Variables, ToolError> {
    let mut fields = present(input);
    fields.insert("workers".to_owned(), json!(input.workers.unwrap_or(0)));
    fields.insert(
        "anyDevice".to_owned(),
        json!(input.any_device.unwrap_or(false)),
    );
    k1_input(fields, "bot").map(|input| bot_make::Variables { input })
}

/// The K1 input of `changeBot`: the fields of `bot` as `base` holds them, with these over them.
///
/// # Errors
/// [`ToolError::Refused`] when the result does not fit K1, or when nothing changes.
pub fn change_input(
    input: &ChangeInput,
    mut base: Map<String, Value>,
) -> Result<bot_change::BotInput, ToolError> {
    let mut over = present(input);
    for key in ["bot", "onHub", "noSchedule", "anyDevice", "defaultAccount"] {
        over.remove(key);
    }
    over.remove("providerDefault");
    if input.provider_default == Some(true) {
        if input.local_model.is_some() {
            return Err(ToolError::Refused("Choose one model source.".to_owned()));
        }
        over.insert("localModel".to_owned(), Value::Null);
    }
    let hub = input.on_hub == Some(true);
    let unscheduled = input.no_schedule == Some(true);
    let anywhere = input.any_device == Some(true);
    let by_default = input.default_account == Some(true);
    if over.is_empty() && !hub && !unscheduled && !anywhere && !by_default {
        return Err(ToolError::Refused(
            "Nothing was changed: give at least one field besides `bot`.".to_owned(),
        ));
    }
    if hub && over.contains_key("place") {
        return Err(ToolError::Refused(
            "Give `place` or `onHub`, not both.".to_owned(),
        ));
    }
    if anywhere && (hub || over.contains_key("place")) {
        return Err(ToolError::Refused(
            "Give `anyDevice`, `place` or `onHub`: one of them.".to_owned(),
        ));
    }
    if by_default && over.contains_key("account") {
        return Err(ToolError::Refused(
            "Give `account` or `defaultAccount`, not both.".to_owned(),
        ));
    }
    if unscheduled && over.contains_key("schedule") {
        return Err(ToolError::Refused(
            "Give `schedule` or `noSchedule`, not both.".to_owned(),
        ));
    }
    if hub || anywhere || over.contains_key("place") {
        base.insert("anyDevice".to_owned(), json!(anywhere));
    }
    let program = base.get("program").cloned().unwrap_or_default();
    let named = over.contains_key("account");
    base.extend(over);
    if hub || anywhere {
        base.insert("place".to_owned(), Value::Null);
    }
    if by_default || (!named && outdated(&program, &base)) {
        base.insert("account".to_owned(), Value::Null);
    }
    if unscheduled {
        base.insert("schedule".to_owned(), Value::Null);
    }
    k1_input(base, "bot")
}
