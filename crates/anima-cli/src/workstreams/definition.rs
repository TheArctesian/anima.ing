//! `anima code stream make` and `change`: the flags of a K1 `WorkstreamInput`. The hub replaces the
//! whole definition, so `change` reads the workstream first and lays the flags over it. The hub
//! checks each value.

use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::documents::{WorkstreamChange, WorkstreamMake, workstream_change, workstream_make};
use super::read::{Full, full};
use super::{render, scope};
use crate::failure::{Failure, Hint};
use crate::input;
use crate::invocation::Invocation;

mod choices;

use choices::{LevelArg, MergeArg};

/// A part of the brief holds at most 8,000 characters; a file may hold 4 bytes for each.
const PURPOSE_BYTES: usize = 32_000;

#[derive(Debug, clap::Args)]
pub struct DefinitionFlags {
    /// 1 to 80 characters on one line.
    #[arg(long)]
    name: Option<String>,
    /// How much is done with no person. A new workstream has full-auto when you give no level.
    #[arg(long, value_enum)]
    level: Option<LevelArg>,
    /// What it is for: not a secret, because agents read it. Or use --purpose-file.
    #[arg(long, conflicts_with = "purpose_file")]
    purpose: Option<String>,
    /// A file that holds the purpose; - reads standard input.
    #[arg(long)]
    purpose_file: Option<PathBuf>,
    /// What does not belong to it.
    #[arg(long)]
    not_part_of_it: Option<String>,
    /// How you know that it is finished.
    #[arg(long)]
    finished_when: Option<String>,
    /// What is not decided yet.
    #[arg(long)]
    open_questions: Option<String>,
    /// The IDs of 1 to 20 projects, comma separated; replaces the list.
    #[arg(long, value_delimiter = ',')]
    projects: Vec<String>,
    /// The ID of the bot that leads it.
    #[arg(long)]
    lead: Option<String>,
    /// Have no lead.
    #[arg(long, conflicts_with = "lead")]
    no_lead: bool,
    /// A branch that the hub may merge into, as REPOSITORY-ID:BRANCH:merge|squash|rebase, with
    /// :own at the end for a project with a merge procedure of its own. Repeat the flag for more;
    /// replaces the list.
    #[arg(long, value_name = "REPOSITORY:BRANCH:METHOD")]
    merge: Vec<MergeArg>,
    /// Have no branch to merge into.
    #[arg(long, conflicts_with = "merge")]
    no_merges: bool,
    /// How many pieces run at one time: 1 or more. A new workstream has 4 at full-auto, else 2.
    #[arg(long)]
    at_once: Option<i64>,
    /// Have a second agent review before a merge.
    #[arg(long, value_name = "true|false")]
    review: Option<bool>,
    /// Permit a merge of a change of the files that define its checks.
    #[arg(long, value_name = "true|false")]
    merges_own_checks: Option<bool>,
    /// Give agents also the text of accounts that are not in "Who may ask".
    #[arg(long, value_name = "true|false")]
    reads_everyone: Option<bool>,
}

fn usage(message: &str, help: &str) -> Failure {
    Failure::Usage {
        message: message.to_owned(),
        hint: Some(Hint::run(help)),
    }
}

impl DefinitionFlags {
    /// The fields of the brief that the flags give.
    fn brief(&self, invocation: &Invocation) -> Result<Map<String, Value>, Failure> {
        let purpose = match &self.purpose_file {
            Some(path) => {
                let what = "the purpose";
                let bytes = input::read(invocation.prompter, path, what, PURPOSE_BYTES)?;
                let text = String::from_utf8(bytes.to_vec()).map_err(|_| Failure::Input {
                    what: what.to_owned(),
                    reason: "it is not UTF-8 text".to_owned(),
                })?;
                Some(text)
            }
            None => self.purpose.clone(),
        };
        Ok(given([
            ("purpose", purpose.map(Value::from)),
            ("notPartOfIt", self.not_part_of_it.clone().map(Value::from)),
            ("finishedWhen", self.finished_when.clone().map(Value::from)),
            (
                "openQuestions",
                self.open_questions.clone().map(Value::from),
            ),
        ]))
    }

    /// The other fields that the flags give.
    fn fields(&self) -> Map<String, Value> {
        let projects = (!self.projects.is_empty()).then(|| json!(self.projects));
        let merges: Vec<Value> = self.merge.iter().map(MergeArg::k1).collect();
        let merges = (self.no_merges || !merges.is_empty()).then_some(Value::Array(merges));
        let lead = self.lead.clone().map(Value::from);
        given([
            ("name", self.name.clone().map(Value::from)),
            ("level", self.level.map(|level| json!(level.k1()))),
            ("projectIds", projects),
            ("leadBotId", lead.or(self.no_lead.then_some(Value::Null))),
            ("merges", merges),
            ("atOnce", self.at_once.map(Value::from)),
            ("review", self.review.map(Value::from)),
            ("mergesOwnChecks", self.merges_own_checks.map(Value::from)),
            ("readsEveryone", self.reads_everyone.map(Value::from)),
        ])
    }
}

/// The fields that have a value.
fn given<const N: usize>(fields: [(&str, Option<Value>); N]) -> Map<String, Value> {
    fields
        .into_iter()
        .filter_map(|(key, value)| Some((key.to_owned(), value?)))
        .collect()
}

/// `base` with the flags laid over it.
fn laid(mut base: Value, brief: Map<String, Value>, fields: Map<String, Value>) -> Value {
    for (key, value) in brief {
        base["brief"][key] = value;
    }
    for (key, value) in fields {
        base[key] = value;
    }
    base
}

/// The K1 input of the workstream as it is.
fn current(stream: &Full) -> Value {
    let shown = serde_json::to_value(stream).unwrap_or_default();
    let mut input = json!({ "confirmed": false });
    for key in [
        "name",
        "level",
        "brief",
        "projectIds",
        "leadBotId",
        "atOnce",
        "review",
        "mergesOwnChecks",
        "readsEveryone",
    ] {
        input[key] = shown[key].clone();
    }
    let merges = shown["merges"].as_array().into_iter().flatten();
    let merges = merges.map(|merge| {
        json!({ "repositoryId": merge["repositoryId"], "branch": merge["branch"],
            "method": merge["method"], "ownProcedure": merge["ownProcedure"] })
    });
    input["merges"] = merges.collect();
    input
}

/// Asks the person when the input has the level `FULL_AUTO`, and marks it as confirmed.
async fn confirmed(invocation: &Invocation, input: &mut Value) -> Result<(), Failure> {
    if input["level"] == "FULL_AUTO" {
        scope::confirm(invocation, &invocation.hub()?, input).await?;
        input["confirmed"] = json!(true);
    }
    Ok(())
}

/// The input as one operation's generated type. The error names no value.
fn typed<T: DeserializeOwned>(input: Value, help: &str) -> Result<T, Failure> {
    serde_json::from_value(input)
        .map_err(|_| usage("A flag has a value that does not fit the workstream.", help))
}

#[derive(Debug, clap::Args)]
pub struct MakeArgs {
    #[command(flatten)]
    flags: DefinitionFlags,
}

impl MakeArgs {
    /// Makes the workstream and prints it.
    ///
    /// # Errors
    /// [`Failure::Usage`] for a missing flag, or when it cannot ask and `--yes` is not set; the
    /// hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let help = "anima code stream make --help";
        let base = json!({
            "level": "FULL_AUTO", "merges": [], "review": true, "mergesOwnChecks": false,
            "readsEveryone": false, "confirmed": false,
            "brief": { "purpose": "", "notPartOfIt": "", "finishedWhen": "", "openQuestions": "" },
        });
        let mut input = laid(base, self.flags.brief(invocation)?, self.flags.fields());
        for (field, flag) in [("name", "--name"), ("projectIds", "--projects")] {
            if input[field].is_null() {
                return Err(usage(&format!("{flag} is needed."), help));
            }
        }
        let no_branch = input["merges"].as_array().is_none_or(Vec::is_empty);
        if input["level"] == "FULL_AUTO" && no_branch {
            let words = "The level full-auto needs --merge. Or give --level work.";
            return Err(usage(words, help));
        }
        confirmed(invocation, &mut input).await?;
        let input = typed(input, help)?;
        let variables = workstream_make::Variables { input };
        let hub = invocation.hub()?;
        let answer = hub.run::<WorkstreamMake>(variables).await?;
        (invocation.output).data(&answer.make_workstream, render::stream)
    }
}

#[derive(Debug, clap::Args)]
pub struct ChangeArgs {
    /// The workstream's ID or name.
    stream: String,
    #[command(flatten)]
    flags: DefinitionFlags,
}

impl ChangeArgs {
    /// Changes the workstream and prints it.
    ///
    /// # Errors
    /// [`Failure::Usage`] when no flag is given, or when it cannot ask and `--yes` is not set;
    /// [`Failure::NotFound`] for an unknown workstream; the hub's refusal (CONFLICT when the
    /// workstream changed since it was read).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let help = "anima code stream change --help";
        let (brief, fields) = (self.flags.brief(invocation)?, self.flags.fields());
        if brief.is_empty() && fields.is_empty() {
            return Err(usage("Nothing to change: give at least one flag.", help));
        }
        let hub = invocation.hub()?;
        let stream = full(&hub, &self.stream).await?;
        let mut input = laid(current(&stream), brief, fields);
        confirmed(invocation, &mut input).await?;
        let variables = workstream_change::Variables {
            id: stream.id,
            revision: stream.revision,
            input: typed(input, help)?,
        };
        let answer = hub.run::<WorkstreamChange>(variables).await?;
        (invocation.output).data(&answer.change_workstream, render::stream)
    }
}
