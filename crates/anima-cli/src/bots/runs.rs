//! `anima code bot runs`: how each run of one bot ended (THR-296, task TH234). The MCP tool
//! `anima_bot_runs` reads the same page.

use chrono::{DateTime, TimeDelta};
use schemars::JsonSchema;
use serde::Deserialize;

use super::documents::{BotRuns, bot_runs};
use super::read::find;
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::{Table, Tone, table::Cell};
use bot_runs::{BotRunReason as Reason, BotRunResult, BotTriggerKind as Kind};

/// One page of runs, as K1 `BotRunPage`.
pub type Page = bot_runs::BotRunsBotRuns;
type Run = bot_runs::BotRunsBotRunsNodes;

/// K1 `BotRunResult`.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, clap::ValueEnum)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResultFilter {
    Succeeded,
    Failed,
    Stopped,
    Lost,
    Refused,
    NotKnown,
}

impl From<ResultFilter> for BotRunResult {
    fn from(filter: ResultFilter) -> Self {
        match filter {
            ResultFilter::Succeeded => Self::SUCCEEDED,
            ResultFilter::Failed => Self::FAILED,
            ResultFilter::Stopped => Self::STOPPED,
            ResultFilter::Lost => Self::LOST,
            ResultFilter::Refused => Self::REFUSED,
            ResultFilter::NotKnown => Self::NOT_KNOWN,
        }
    }
}

/// Which runs to read: `bot` is the ID.
#[derive(Debug)]
pub struct Query {
    pub bot: String,
    pub result: Option<ResultFilter>,
    pub first: i64,
    pub after: Option<String>,
}

/// One page of the runs of a bot, newest first.
///
/// # Errors
/// The hub's refusal.
pub async fn page(hub: &Hub, query: Query) -> Result<Page, Failure> {
    let variables = bot_runs::Variables {
        bot: query.bot,
        result: query.result.map(Into::into),
        first: query.first,
        after: query.after,
    };
    Ok(hub.run::<BotRuns>(variables).await?.bot_runs)
}

#[derive(Debug, clap::Args)]
pub struct RunsArgs {
    /// The bot's ID or name.
    bot: String,
    /// Only the runs with this result. An active run has none.
    #[arg(long, value_enum)]
    result: Option<ResultFilter>,
    /// How many runs, 1 to 100.
    #[arg(long, default_value_t = 20)]
    first: i64,
    /// The cursor that the page before printed.
    #[arg(long)]
    after: Option<String>,
}

impl RunsArgs {
    /// Prints one page of runs, newest first, and the cursor of the next page.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown bot; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let query = Query {
            bot: find(&hub, &self.bot).await?.id,
            result: self.result,
            first: self.first,
            after: self.after,
        };
        let page = page(&hub, query).await?;
        if let Some(cursor) = page.page_info.end_cursor.as_deref()
            && page.page_info.has_next_page
        {
            invocation.output.note(&format!("More: --after {cursor}"));
        }
        invocation.output.data(&page, |page| table(&page.nodes))
    }
}

/// The runs of one page, one to a row.
fn table(runs: &[Run]) -> Table {
    let mut table = Table::new(vec![
        "STARTED",
        "RESULT",
        "REASON",
        "STARTED BY",
        "MACHINE",
        "DURATION",
        "THREAD",
    ]);
    for run in runs {
        table.row(vec![
            run.started_at.as_str().into(),
            result(run.result.as_ref()),
            run.reason.as_ref().map_or("-", reason).into(),
            started_by(run).into(),
            run.device_id.as_deref().unwrap_or("hub").into(),
            duration(&run.started_at, run.ended_at.as_deref()).into(),
            run.thread.as_deref().unwrap_or("-").into(),
        ]);
    }
    table
}

fn result(result: Option<&BotRunResult>) -> Cell {
    let (word, tone) = match result {
        None => ("active", Tone::Accent),
        Some(BotRunResult::SUCCEEDED) => ("succeeded", Tone::Good),
        Some(BotRunResult::FAILED) => ("failed", Tone::Bad),
        Some(BotRunResult::STOPPED) => ("stopped", Tone::Muted),
        Some(BotRunResult::LOST) => ("lost", Tone::Bad),
        Some(BotRunResult::REFUSED) => ("refused", Tone::Warning),
        Some(BotRunResult::NOT_KNOWN) => ("not known", Tone::Warning),
        Some(BotRunResult::Other(word)) => (word.as_str(), Tone::Plain),
    };
    Cell::toned(word, tone)
}

/// The reason in words; a run that completed needs none. A newer hub can send a new word.
fn reason(reason: &Reason) -> &str {
    match reason {
        Reason::COMPLETED => "-",
        Reason::STEP_FAILED => "a step of the run failed",
        Reason::ISOLATION_FAILED => "the isolation of the run failed",
        Reason::SECRET_FAILED => "a secret could not be given to it",
        Reason::WORKSPACE_FAILED => "its workspace could not be made",
        Reason::PROGRAM_MISMATCH => "the program was not the expected one",
        Reason::TIMED_OUT => "it took too long",
        Reason::LIMIT_DISK => "it used too much disk",
        Reason::BUFFER_FULL => "its output was not taken in time",
        Reason::SIGN_IN_REMOVED => "the sign-in was removed",
        Reason::SIGN_IN_REFUSED => "the vendor refused the account",
        Reason::TURN_FAILED => "the last turn failed",
        Reason::START_FAILED => "the program did not start",
        Reason::PROGRAM_FAILED => "the program ended with an error",
        Reason::PROGRAM_KILLED => "something ended the program",
        Reason::OTHER_FAILURE => "a different failure",
        Reason::BOT_STOPPED => "the bot was stopped",
        Reason::OPERATOR => "the operator stopped it",
        Reason::THREAD_ENDED => "its thread was ended",
        Reason::STOPPED_WITHOUT_RUNNER => "stopped while the runner was away",
        Reason::NOT_FOLLOWED => "the hub no longer followed it",
        Reason::RUNNER_LOST => "the runner no longer had it",
        Reason::ORPHAN => "the runner lost the hub for too long",
        Reason::UPDATE => "the runner stopped during it",
        Reason::LAUNCH_UNKNOWN => "the hub does not know its start",
        Reason::NODE_UNAVAILABLE => "the machine left the hub",
        Reason::SLOTS_FULL => "the runner was full",
        Reason::EGRESS_OPEN => "the network of the runner was open",
        Reason::TOO_SMALL => "the machine is too small",
        Reason::RUNNER_REFUSED => "the runner refused it",
        Reason::NODE_REFUSED => "the machine refused it",
        Reason::NOT_STARTED => "the machine did not start it",
        Reason::INTERRUPTED => "the last turn was interrupted",
        Reason::NOT_SHARED => "its thread is not shared",
        Reason::NO_TURN => "its thread has no turn",
        Reason::TURN_NOT_ENDED => "the last turn did not end",
        Reason::NOT_RECORDED => "an older hub kept no record of the end",
        Reason::UNKNOWN_OUTCOME => "the runner gave an unknown end",
        Reason::UNKNOWN_STOP => "it stopped for an unknown reason",
        Reason::Other(word) => word,
    }
}

/// The kind and the reference of the trigger, both made by the hub; `-` when it is gone.
fn started_by(run: &Run) -> String {
    let Some(trigger) = &run.trigger else {
        return "-".to_owned();
    };
    let kind = match &trigger.kind {
        Kind::SCHEDULE => "schedule",
        Kind::MENTION => "mention",
        Kind::LABEL => "label",
        Kind::FAILED_WORKFLOW_RUN => "failed workflow run",
        Kind::ISSUE_OPENED => "issue opened",
        Kind::PULL_REQUEST_OPENED => "pull request opened",
        Kind::MANUAL => "by hand",
        Kind::WORKSTREAM => "workstream",
        Kind::Other(word) => word,
    };
    format!("{kind} {}", trigger.reference)
}

/// `-` while the run is active.
fn duration(started: &str, ended: Option<&str>) -> String {
    let time = |text: &str| DateTime::parse_from_rfc3339(text).ok();
    let Some((started, ended)) = time(started).zip(ended.and_then(time)) else {
        return "-".to_owned();
    };
    let seconds = (ended - started).max(TimeDelta::zero()).num_seconds();
    match (seconds / 3600, seconds / 60 % 60, seconds % 60) {
        (0, 0, seconds) => format!("{seconds} s"),
        (0, minutes, seconds) => format!("{minutes} min {seconds} s"),
        (hours, minutes, _) => format!("{hours} h {minutes} min"),
    }
}
