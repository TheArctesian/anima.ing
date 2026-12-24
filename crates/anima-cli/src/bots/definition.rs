//! `anima code bot make` and `change`: the flags of a K1 `BotInput`. The hub replaces the whole
//! definition, so `change` reads the bot first and lays the flags over it. The hub checks each
//! value; a refusal names the field, never the instructions (THR-280).

use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::documents::{BotChange, BotMake, bot_change, bot_make};
use super::read::full;
use super::render;
use crate::failure::{Failure, Hint};
use crate::input;
use crate::invocation::Invocation;

pub(super) mod choices;

use choices::{DayArg, EventArg, ProgramArg};

/// The instructions hold at most 20,000 characters; a file may hold 4 bytes for each.
const INSTRUCTIONS_BYTES: usize = 80_000;

#[derive(Debug, Default, clap::Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each bool is one switch of the command line, and clap keeps them apart"
)]
pub struct DefinitionFlags {
    /// 1 to 32 lower-case letters, digits and hyphens, with a letter first.
    #[arg(long)]
    name: Option<String>,
    /// The agent program of each run.
    #[arg(long, value_enum)]
    program: Option<ProgramArg>,
    /// Use @ollama/model, @lmstudio/model or @local/port/model on the chosen node, with supervised tools.
    #[arg(long)]
    local_model: Option<String>,
    /// Return to the program's default provider and full access.
    #[arg(long, conflicts_with = "local_model")]
    provider_default: bool,
    /// The ID of the hub project.
    #[arg(long)]
    project: Option<String>,
    /// The ID of a repository of the project.
    #[arg(long)]
    repository: Option<String>,
    /// Run on the hub (the default for a new bot).
    #[arg(long, conflicts_with_all = ["device", "folder"])]
    on_hub: bool,
    /// Let the hub pick the machine of each run: the hub or a node that offers the project,
    /// the one with the fewest active runs (THR-291).
    #[arg(long, conflicts_with_all = ["on_hub", "device", "folder"])]
    any_device: bool,
    /// Run on this node (its ID), with --folder.
    #[arg(long, requires = "folder")]
    device: Option<String>,
    /// The folder that the node offered for this program and project.
    #[arg(long, requires = "device")]
    folder: Option<String>,
    /// The instructions: not a secret. Or use --instructions-file.
    #[arg(long, conflicts_with = "instructions_file")]
    instructions: Option<String>,
    /// A file that holds the instructions; - reads standard input.
    #[arg(long)]
    instructions_file: Option<PathBuf>,
    /// A time of day, HH:MM, with --days.
    #[arg(long, conflicts_with = "every_hours")]
    at: Option<String>,
    /// The days of --at, such as mon,fri (or repeat the flag).
    #[arg(long, value_enum, value_delimiter = ',')]
    days: Vec<DayArg>,
    /// An interval of 1 to 168 hours, in place of --at.
    #[arg(long)]
    every_hours: Option<i64>,
    /// The IANA time zone of the schedule, such as Europe/Berlin.
    #[arg(long)]
    time_zone: Option<String>,
    /// Take the schedule away.
    #[arg(long, conflicts_with_all = ["at", "days", "every_hours", "time_zone"])]
    no_schedule: bool,
    /// The events of GitHub that start a run, comma separated; replaces the list.
    #[arg(long, value_enum, value_delimiter = ',')]
    events: Vec<EventArg>,
    /// Start no run for an event of GitHub.
    #[arg(long, conflicts_with = "events")]
    no_events: bool,
    /// How many workers one run may start: 0 or more.
    #[arg(long)]
    workers: Option<i64>,
}

fn usage(message: &str, help: &str) -> Failure {
    Failure::Usage {
        message: message.to_owned(),
        hint: Some(Hint::run(help)),
    }
}

impl DefinitionFlags {
    fn is_empty(&self) -> bool {
        let texts = [&self.name, &self.project, &self.repository, &self.device];
        texts.iter().all(|text| text.is_none())
            && self.program.is_none()
            && self.local_model.is_none()
            && !self.provider_default
            && !self.on_hub
            && !self.any_device
            && self.instructions.is_none()
            && self.instructions_file.is_none()
            && self.at.is_none()
            && self.days.is_empty()
            && self.every_hours.is_none()
            && self.time_zone.is_none()
            && !self.no_schedule
            && self.events.is_empty()
            && !self.no_events
            && self.workers.is_none()
    }

    fn instructions(&self, invocation: &Invocation) -> Result<Option<String>, Failure> {
        if let Some(text) = &self.instructions {
            return Ok(Some(text.clone()));
        }
        let Some(path) = &self.instructions_file else {
            return Ok(None);
        };
        let bytes = input::read(
            invocation.prompter,
            path,
            "the instructions",
            INSTRUCTIONS_BYTES,
        )?;
        String::from_utf8(bytes.to_vec())
            .map(Some)
            .map_err(|_| Failure::Input {
                what: "the instructions".to_owned(),
                reason: "it is not UTF-8 text".to_owned(),
            })
    }

    /// `base` (the input fields of a bot, or none) with the flags laid over it.
    fn apply(&self, mut base: Map<String, Value>, instructions: Option<String>) -> Value {
        let texts = [
            ("name", &self.name),
            ("localModel", &self.local_model),
            ("projectId", &self.project),
            ("repositoryId", &self.repository),
        ];
        for (key, value) in texts {
            if let Some(text) = value {
                base.insert(key.to_owned(), json!(text));
            }
        }
        if self.provider_default {
            base.remove("localModel");
        }
        if let Some(program) = self.program {
            base.insert("program".to_owned(), json!(program.k1()));
        }
        if let Some(text) = instructions {
            base.insert("instructions".to_owned(), json!(text));
        }
        if self.on_hub || self.any_device {
            base.insert("place".to_owned(), Value::Null);
            base.insert("anyDevice".to_owned(), json!(self.any_device));
        }
        if let (Some(device), Some(folder)) = (&self.device, &self.folder) {
            base.insert("anyDevice".to_owned(), json!(false));
            base.insert(
                "place".to_owned(),
                json!({ "deviceId": device, "folder": folder }),
            );
        }
        self.apply_schedule(&mut base);
        if self.no_events || !self.events.is_empty() {
            let events: Vec<&str> = self.events.iter().map(|event| event.k1()).collect();
            base.insert("events".to_owned(), json!(events));
        }
        if let Some(workers) = self.workers {
            base.insert("workers".to_owned(), json!(workers));
        }
        Value::Object(base)
    }

    fn apply_schedule(&self, base: &mut Map<String, Value>) {
        if self.no_schedule {
            base.insert("schedule".to_owned(), Value::Null);
            return;
        }
        let touched = self.at.is_some()
            || !self.days.is_empty()
            || self.every_hours.is_some()
            || self.time_zone.is_some();
        if !touched {
            return;
        }
        let mut schedule = match base.remove("schedule") {
            Some(Value::Object(schedule)) => schedule,
            _ => Map::new(),
        };
        if let Some(time) = &self.at {
            schedule.insert("time".to_owned(), json!(time));
            schedule.remove("everyHours");
        }
        if let Some(hours) = self.every_hours {
            schedule.insert("everyHours".to_owned(), json!(hours));
            schedule.remove("time");
            schedule.remove("days");
        }
        if !self.days.is_empty() {
            let days: Vec<&str> = self.days.iter().map(|day| day.k1()).collect();
            schedule.insert("days".to_owned(), json!(days));
        }
        if let Some(zone) = &self.time_zone {
            schedule.insert("timeZone".to_owned(), json!(zone));
        }
        base.insert("schedule".to_owned(), Value::Object(schedule));
    }
}

/// The input as one operation's generated type; serde checks every value. The error names no
/// value, so never the instructions.
fn typed<T: DeserializeOwned>(input: Value, help: &str) -> Result<T, Failure> {
    if input["schedule"].is_object() && input["schedule"]["timeZone"].is_null() {
        return Err(usage("--time-zone is needed with a schedule.", help));
    }
    for needed in [
        "name",
        "program",
        "projectId",
        "repositoryId",
        "instructions",
    ] {
        if input.get(needed).is_none_or(Value::is_null) {
            let flag = match needed {
                "projectId" => "project",
                "repositoryId" => "repository",
                other => other,
            };
            return Err(usage(&format!("--{flag} is needed."), help));
        }
    }
    serde_json::from_value(input)
        .map_err(|_| usage("A flag has a value the hub cannot read.", help))
}

#[derive(Debug, clap::Args)]
pub struct MakeArgs {
    #[command(flatten)]
    flags: DefinitionFlags,
}

impl MakeArgs {
    /// Makes the bot and prints it. It waits until its terms are confirmed.
    ///
    /// # Errors
    /// [`Failure::Usage`] for a missing or unreadable flag; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let help = "anima code bot make --help";
        let instructions = self.flags.instructions(invocation)?;
        let base = Map::from_iter([
            ("workers".to_owned(), json!(0)),
            ("events".to_owned(), json!([])),
            ("anyDevice".to_owned(), json!(false)),
        ]);
        let input = typed(self.flags.apply(base, instructions), help)?;
        let hub = invocation.hub()?;
        let answer = hub.run::<BotMake>(bot_make::Variables { input }).await?;
        invocation
            .output
            .note("Confirm its terms before the first run: anima code bot confirm.");
        invocation.output.data(&answer.make_bot, render::bot)
    }
}

#[derive(Debug, clap::Args)]
pub struct ChangeArgs {
    /// The bot's ID or name.
    bot: String,
    #[command(flatten)]
    flags: DefinitionFlags,
}

impl ChangeArgs {
    /// Changes the bot and prints it. Each change clears the confirmation of its terms.
    ///
    /// # Errors
    /// [`Failure::Usage`] when no flag is given; [`Failure::NotFound`] for an unknown bot; the
    /// hub's refusal (CONFLICT when the bot changed since it was read).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let help = "anima code bot change --help";
        if self.flags.is_empty() {
            return Err(usage("Nothing to change: give at least one flag.", help));
        }
        let instructions = self.flags.instructions(invocation)?;
        let hub = invocation.hub()?;
        let bot = full(&hub, &self.bot).await?;
        let input = typed(self.flags.apply(base(&bot), instructions), help)?;
        let variables = bot_change::Variables {
            id: bot.id.clone(),
            revision: bot.revision,
            input,
        };
        let answer = hub.run::<BotChange>(variables).await?;
        invocation
            .output
            .note("The terms need a new confirmation: anima code bot confirm.");
        invocation.output.data(&answer.change_bot, render::bot)
    }
}

/// The input fields of a bot as `bot` returned it.
#[must_use]
pub fn base(bot: &super::read::Full) -> Map<String, Value> {
    let read = serde_json::to_value(bot).unwrap_or_default();
    let mut base = Map::new();
    for key in [
        "name",
        "program",
        "localModel",
        "projectId",
        "repositoryId",
        "instructions",
        "events",
        "workers",
    ] {
        base.insert(key.to_owned(), read[key].clone());
    }
    let place = &read["place"];
    let on_node = place["deviceId"].is_string();
    let mut node = place.clone();
    if let Value::Object(fields) = &mut node {
        fields.remove("anyDevice");
    }
    base.insert("place".to_owned(), if on_node { node } else { Value::Null });
    base.insert(
        "anyDevice".to_owned(),
        json!(place["anyDevice"].as_bool().unwrap_or(false)),
    );
    let mut schedule = read["schedule"].clone();
    if let Value::Object(fields) = &mut schedule {
        fields.retain(|_, value| !value.is_null());
        if fields.contains_key("everyHours") {
            fields.remove("days");
        }
    }
    base.insert("schedule".to_owned(), schedule);
    base
}
