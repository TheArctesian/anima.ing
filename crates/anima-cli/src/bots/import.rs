//! `anima code bot import` and `export` (THR-292). Import shows the bots that the hub reads from
//! the files of another app, and the fields that stay behind; it makes no bot. Export writes the
//! Anima bot file of one bot.

use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::PathBuf;

use serde_json::Value;

use super::documents::{BotExport, BotImportPreview, bot_export, bot_import_preview};
use super::read::find;
use super::source_files::{self, Gathered, Source};
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;

/// The answer of `botImportPreview`.
pub type Preview = bot_import_preview::BotImportPreviewBotImportPreview;

/// The bot files of other apps and of Anima.
#[derive(Debug, clap::Subcommand)]
pub enum BotFileCommand {
    /// Show the bots that the files of another app give, and what stays behind; makes no bot.
    Import(ImportArgs),
    /// Write the Anima bot file of one bot.
    Export(ExportArgs),
}

impl BotFileCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// As [`ImportArgs::run`] and [`ExportArgs::run`].
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Import(args) => args.run(invocation).await,
            Self::Export(args) => args.run(invocation).await,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct ImportArgs {
    /// The app that wrote the definitions.
    #[arg(value_enum)]
    source: Source,
    /// Files or folders on this computer. A folder is read where the source keeps its files.
    paths: Vec<PathBuf>,
    /// Read the source from this repository of the hub, at its default branch.
    #[arg(long, conflicts_with_all = ["paths", "link"])]
    repository: Option<String>,
    /// Read the source from this GitHub address (`https://github.com/<owner>/<repo>/blob|tree/...`).
    #[arg(long, conflicts_with = "paths")]
    link: Option<String>,
}

/// Where the hub reads the files.
pub enum Origin {
    Files(Vec<source_files::SourceFile>),
    Repository(String),
    Link(String),
}

/// The K1 name of a source.
#[must_use]
pub fn k1_source(source: Source) -> bot_import_preview::BotImportSource {
    use bot_import_preview::BotImportSource as K1;
    match source {
        Source::ClaudeCodeAgent => K1::CLAUDE_CODE_AGENT,
        Source::CodexAgent => K1::CODEX_AGENT,
        Source::GithubWorkflow => K1::GITHUB_WORKFLOW,
        Source::Hermes => K1::HERMES,
        Source::Openclaw => K1::OPENCLAW,
        Source::Orca => K1::ORCA,
        Source::GrokAgent => K1::GROK_AGENT,
        Source::CopilotAgent => K1::COPILOT_AGENT,
        Source::OpencodeAgent => K1::OPENCODE_AGENT,
        Source::Anima => K1::ANIMA,
    }
}

/// Asks the hub for the drafts of `source` from `origin`.
///
/// # Errors
/// The hub's refusal.
pub async fn preview(hub: &Hub, source: Source, origin: Origin) -> Result<Preview, Failure> {
    let (files, repository_id, link) = match origin {
        Origin::Files(files) => (files, None, None),
        Origin::Repository(id) => (Vec::new(), Some(id), None),
        Origin::Link(link) => (Vec::new(), None, Some(link)),
    };
    let files = (files.into_iter())
        .map(|file| bot_import_preview::BotImportFile {
            path: file.path,
            text: file.text,
        })
        .collect();
    let input = bot_import_preview::BotImportInput {
        source: k1_source(source),
        files,
        repository_id,
        link,
    };
    let variables = bot_import_preview::Variables { input };
    Ok(hub
        .run::<BotImportPreview>(variables)
        .await?
        .bot_import_preview)
}

impl ImportArgs {
    /// Prints the drafts and the files that gave no bot; with `--json`, K1 `BotImportPreview`.
    ///
    /// # Errors
    /// [`Failure::Usage`] without a place to read; a file that cannot be read; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let (origin, kept) = match (self.repository, self.link) {
            (Some(id), _) => (Origin::Repository(id), Vec::new()),
            (None, Some(link)) => (Origin::Link(link), Vec::new()),
            (None, None) if self.paths.is_empty() => return Err(nowhere()),
            (None, None) => {
                let Gathered { files, skipped, .. } =
                    source_files::gather(self.source, &self.paths)?;
                (Origin::Files(files), skipped)
            }
        };
        let hub = invocation.hub()?;
        let answer = preview(&hub, self.source, origin).await?;
        let mut shown = serde_json::to_value(&answer).unwrap_or_default();
        if let Some(skipped) = shown["skipped"].as_array_mut() {
            let local = kept
                .into_iter()
                .map(|(origin, reason)| serde_json::json!({ "origin": origin, "reason": reason }));
            skipped.extend(local);
        }
        invocation.output.data(&shown, render)
    }
}

fn nowhere() -> Failure {
    Failure::Usage {
        message: "Name files or folders, or give --repository or --link.".to_owned(),
        hint: Some(Hint::run(
            "anima code bot import claude-code-agent .claude/agents",
        )),
    }
}

fn text(value: &Value) -> String {
    match value {
        Value::Null => "-".to_owned(),
        Value::String(text) => text.clone(),
        Value::Array(items) if items.is_empty() => "-".to_owned(),
        Value::Array(items) => items.iter().map(text).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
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

/// One row for each draft, then one for each file that gave no bot. The instructions are in
/// `--json`; a row is too narrow for them.
fn render(preview: &Value) -> Table {
    let mut table = Table::new(vec![
        "FILE",
        "BOT",
        "PROGRAM",
        "SCHEDULE",
        "EVENTS",
        "STAYS BEHIND",
    ]);
    let none = Vec::new();
    for draft in preview["drafts"].as_array().unwrap_or(&none) {
        table.row(vec![
            text(&draft["origin"]).into(),
            text(&draft["name"]).into(),
            text(&draft["program"]).into(),
            schedule(&draft["schedule"]).into(),
            text(&draft["events"]).into(),
            text(&draft["leftOut"]).into(),
        ]);
    }
    for skip in preview["skipped"].as_array().unwrap_or(&none) {
        let reason = format!("not imported: {}", text(&skip["reason"]));
        let empty = || "-".into();
        table.row(vec![
            text(&skip["origin"]).into(),
            empty(),
            empty(),
            empty(),
            empty(),
            reason.into(),
        ]);
    }
    table
}

#[derive(Debug, clap::Args)]
pub struct ExportArgs {
    /// The bot's ID or name.
    bot: String,
    /// Write the file here; it must not exist. Without it, the file goes to standard output.
    #[arg(long)]
    out: Option<PathBuf>,
}

impl ExportArgs {
    /// Prints or writes the Anima bot file (`anima.bot/1`): the definition without its place,
    /// its repository or who may ask.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown bot; a file that cannot be written; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let id = find(&hub, &self.bot).await?.id;
        let file = hub
            .run::<BotExport>(bot_export::Variables { id })
            .await?
            .bot_export;
        let Some(path) = self.out else {
            return invocation.output.file(&with_line_end(file));
        };
        write_new(&path, &with_line_end(file))?;
        invocation
            .output
            .note(&format!("Wrote {}.", path.display()));
        Ok(())
    }
}

fn with_line_end(mut file: String) -> String {
    if !file.ends_with('\n') {
        file.push('\n');
    }
    file
}

/// Writes a file that does not exist yet, readable by this user only: the instructions of a bot
/// can be private.
fn write_new(path: &std::path::Path, text: &str) -> Result<(), Failure> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let failed = |error: std::io::Error| Failure::Write {
        reason: format!("{}: {}", path.display(), error.kind()),
    };
    let mut file = options.open(path).map_err(failed)?;
    file.write_all(text.as_bytes()).map_err(failed)
}
