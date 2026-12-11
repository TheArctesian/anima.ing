//! One reader for each source (THR-292). Each takes the files that the person chose and gives,
//! for each file or job, what it found or why it gave nothing. A reader copies only an allowed
//! field; it names each other field by [`names::field`], never with its value.

mod agents;
pub mod anima;
mod codex;
mod frontmatter;
mod orca;
mod profile;
mod workflow;
mod yaml;

use super::model::{Found, Skip, Source, SourceFile};
use super::names;

/// What one file or one job gave.
pub(super) type Outcome = Result<Found, Skip>;

/// What `files` of `source` give, in the order of the files.
pub(super) fn read(source: Source, files: &[SourceFile]) -> Vec<Outcome> {
    match source {
        Source::ClaudeCodeAgent | Source::GrokAgent => agents::read(files, ".md"),
        Source::CopilotAgent => agents::read(files, ".agent.md"),
        Source::OpencodeAgent => agents::read_unnamed(files),
        Source::CodexAgent => codex::read(files),
        Source::GithubWorkflow => workflow::read(files),
        Source::Hermes => profile::read(files, profile::Kind::Hermes),
        Source::Openclaw => profile::read(files, profile::Kind::Openclaw),
        Source::Orca => orca::read(files),
        Source::Anima => anima::read(files),
    }
}

/// Whether a reader of `source` reads a file at `path`: the hub reads only these from GitHub.
#[must_use]
pub fn wants(source: Source, path: &str) -> bool {
    let name = names::file_name(path);
    match source {
        Source::ClaudeCodeAgent
        | Source::GrokAgent
        | Source::CopilotAgent
        | Source::OpencodeAgent => names::has_extension(name, "md"),
        Source::CodexAgent => names::has_extension(name, "toml"),
        Source::GithubWorkflow => {
            names::has_extension(name, "yml") || names::has_extension(name, "yaml")
        }
        Source::Hermes => name == "SOUL.md" || path.ends_with("cron/jobs.json"),
        Source::Openclaw => {
            matches!(name, "SOUL.md" | "IDENTITY.md") || path.ends_with("cron/jobs.json")
        }
        Source::Orca => name == "SOUL.md" || path.ends_with("dev.orca.bot-sharing/bot.json"),
        Source::Anima => names::has_extension(name, "json"),
    }
}

/// The skip of a file that this source does not read.
fn not_of_this_source(file: &SourceFile) -> Outcome {
    Err(Skip::new(&file.path, "not a file of this source"))
}

/// The names of the keys of a map that are not in `allowed`, as "Stays behind" shows them.
fn other_keys<'a>(
    keys: impl IntoIterator<Item = Option<&'a str>>,
    allowed: &[&str],
) -> Vec<String> {
    keys.into_iter()
        .filter(|key| key.is_none_or(|key| !allowed.contains(&key)))
        .map(|key| names::field(key.unwrap_or_default()))
        .collect()
}

/// The instructions of an agent: its description as the first line, then its prompt.
fn with_description(description: Option<&str>, prompt: &str) -> String {
    match description.map(str::trim).filter(|line| !line.is_empty()) {
        Some(line) => format!("{line}\n\n{prompt}"),
        None => prompt.to_owned(),
    }
}
