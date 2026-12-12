//! What an import takes and gives (K1 `BotImportSource`, `BotImportPreview`; THR-292).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;

use crate::fleet::bots::model::{EventKind, Program, Schedule};

/// The app that wrote the definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "BotImportSource")]
pub enum Source {
    /// Markdown with frontmatter in `.claude/agents/`.
    ClaudeCodeAgent,
    /// TOML in `.codex/agents/`.
    CodexAgent,
    /// A workflow of GitHub Actions that runs claude-code-action or codex-action.
    GithubWorkflow,
    /// A profile of Hermes Agent: `SOUL.md` and `cron/jobs.json`.
    Hermes,
    /// An `OpenClaw` workspace: `SOUL.md`, `IDENTITY.md` and `cron/jobs.json`.
    Openclaw,
    /// A bot package of Orca: `dev.orca.bot-sharing/bot.json` and `SOUL.md`.
    Orca,
    /// Markdown with frontmatter in `.grok/agents/`.
    GrokAgent,
    /// Markdown with frontmatter in `.github/agents/` (`*.agent.md`).
    CopilotAgent,
    /// Markdown with frontmatter in `.opencode/agents/`.
    OpencodeAgent,
    /// An Anima bot file of `botExport` (`anima.bot/1`).
    Anima,
}

/// Whether `path` ends with the whole segments of `tail`.
fn ends_with_segments(path: &str, tail: &str) -> bool {
    path == tail
        || path
            .strip_suffix(tail)
            .is_some_and(|head| head.ends_with('/'))
}

impl Source {
    /// The folder of a repository that the hub reads for this source, at its default branch:
    /// the agent folder, the workflows, or the root for a profile, a package or a bot file.
    #[must_use]
    pub const fn folder(self) -> &'static str {
        match self {
            Self::ClaudeCodeAgent => ".claude/agents",
            Self::CodexAgent => ".codex/agents",
            Self::GithubWorkflow => ".github/workflows",
            Self::GrokAgent => ".grok/agents",
            Self::CopilotAgent => ".github/agents",
            Self::OpencodeAgent => ".opencode/agents",
            Self::Hermes | Self::Openclaw | Self::Orca | Self::Anima => "",
        }
    }

    /// The folders under [`Source::folder`] that hold a file of this source, the folder itself
    /// first.
    #[must_use]
    pub const fn subfolders(self) -> &'static [&'static str] {
        match self {
            Self::Hermes | Self::Openclaw => &["", "cron"],
            Self::Orca => &["", "dev.orca.bot-sharing"],
            _ => &[""],
        }
    }

    /// Whether an API key may read `path` of a repository for this source, a file when `file` is
    /// set and else a folder (R-NEW-importfolders, OD-THR161): for an agent or a workflow, only its
    /// folder (`.claude/agents` and the others, at the root or under a folder) and a file of the
    /// source directly in it; for a profile or a package, a folder (the hub reads only its fixed
    /// files there) or one of its fixed files. An Anima bot file has no fixed place, so a key reads
    /// none from a repository. `codeFile` refuses a key each other file (PRJ-033).
    #[must_use]
    pub fn key_may_read(self, path: &str, file: bool) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        let fixed = |names: &[&str], tails: &[&str]| {
            !file
                || names.contains(&name)
                || tails.iter().any(|tail| ends_with_segments(path, tail))
        };
        match self {
            Self::Anima => false,
            Self::Hermes => fixed(&["SOUL.md"], &["cron/jobs.json"]),
            Self::Openclaw => fixed(&["SOUL.md", "IDENTITY.md"], &["cron/jobs.json"]),
            Self::Orca => fixed(&["SOUL.md"], &["dev.orca.bot-sharing/bot.json"]),
            _ => {
                let folder = if file {
                    path.rsplit_once('/').map_or("", |(parent, _)| parent)
                } else {
                    path
                };
                ends_with_segments(folder, self.folder())
                    && (!file || super::readers::wants(self, path))
            }
        }
    }
}

/// One file of the source, by its path relative to the folder that the person chose, or to the
/// root of the repository. Untrusted text that may hold a secret: never logged, never stored.
#[derive(Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub path: String,
    pub text: String,
}

/// The text of a file is never printed, not even in a test failure.
impl std::fmt::Debug for SourceFile {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SourceFile")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

/// A bot that `makeBot` can make, once the person chooses its repository and its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// The path of the file that gave it.
    pub origin: String,
    /// A valid bot name (THR-263), unique in this import.
    pub name: String,
    pub program: Program,
    /// 1 to 20,000 characters, with no control character other than a line end or a tab.
    pub instructions: String,
    pub schedule: Option<Schedule>,
    /// Each kind once, in a fixed order.
    pub events: Vec<EventKind>,
    /// The names of the fields that stay behind; never a value.
    pub left_out: Vec<String>,
}

/// A file, a job or a schedule that gave no draft. The reason is fixed words, at most with a
/// name that [`super::names::field`] let through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skip {
    pub origin: String,
    pub reason: String,
}

impl Skip {
    pub(super) fn new(origin: &str, reason: &str) -> Self {
        Self {
            origin: origin.to_owned(),
            reason: reason.to_owned(),
        }
    }
}

/// The answer of `botImportPreview`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preview {
    pub drafts: Vec<Draft>,
    pub skipped: Vec<Skip>,
}

/// What a reader found in one file or one job, before the name and the instructions are made
/// valid ([`super::finish`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Found {
    pub origin: String,
    /// The name of the source, as it wrote it.
    pub name: String,
    pub program: Program,
    pub instructions: String,
    pub schedule: Option<Schedule>,
    pub events: Vec<EventKind>,
    pub left_out: Vec<String>,
}

impl Found {
    /// A definition with only a name and instructions, for `program`.
    pub(super) fn new(origin: &str, name: &str, program: Program, instructions: String) -> Self {
        Self {
            origin: origin.to_owned(),
            name: name.to_owned(),
            program,
            instructions,
            schedule: None,
            events: Vec::new(),
            left_out: Vec::new(),
        }
    }
}
