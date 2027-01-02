//! The non-secret state clients can read for one runner thread.
use super::{LastTurn, Queued, Workspace};
use crate::drive::{Effort, Mode, Program, Usage};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// What a thread does now, by the order of trust of THR-085: the end of the process first, then
/// the stream of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Starting,
    Working,
    /// A request waits for the person; only an answer, a stop or the end of the process clears
    /// it (THR-086, THR-087).
    NeedsYou,
    Idle,
    /// The program ended; `Stopped` tells why in [`ThreadRow::ended`].
    Stopped,
    /// No source can tell the state (THR-086).
    Unknown,
}

/// How the program of a thread ended (THR-296): the one fact of an end that leaves the computer. It
/// holds no text of the program and no code of its exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgramEnd {
    /// It ended by itself, with no error.
    Finished,
    /// It ended with an error, or the runner ended it because it did not work.
    Error,
    /// A signal ended it, and nobody asked the runner for the end.
    Killed,
    /// Somebody asked the runner to end it. A program that still runs has this word from the
    /// request on.
    Asked,
}

/// The provider route fixed at thread start (TH118). No address or credential is accepted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderAddress {
    /// Experimental pass-through only, never shortening (R-400).
    Relay,
    /// Registered hub identity only. The holder chooses the listener and credential.
    Local { origin: String, model: String },
}

impl ThreadRow {
    #[must_use]
    pub fn uses_local_model(&self) -> bool {
        matches!(self.provider_address, Some(ProviderAddress::Local { .. }))
    }
}

/// The native parent and exact provider turn copied by a person-started side chat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lineage {
    pub parent: Uuid,
    pub source_turn: String,
}

/// One thread of the runner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent capability flags on the compatible runner wire"
)]
pub struct ThreadRow {
    /// The route, never its secret address; absent in records from before TH118.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_address: Option<ProviderAddress>,
    /// The runner registered this local start for read-only workspace previews.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub preview_files: bool,
    pub id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineage: Option<Lineage>,
    /// The thread whose agent started this one with the tools of its tree (THR-066, THR-072);
    /// absent for a root and in records from before TH80.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<Uuid>,
    /// Why the agents of the tree of this root wait for the person (THR-110): set on the root
    /// only, and cleared only by the person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree_held: Option<String>,
    /// The soft limit at which the tree of this root waits for the answer of the person
    /// (THR-114); set with `tree_held`, on the root only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree_limit: Option<super::Guidance>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub side_chat_capable: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub local_terminal_capable: bool,
    pub program: Program,
    pub folder: PathBuf,
    pub mode: Mode,
    pub model: Option<String>,
    pub state: RunState,
    /// The handle of the account profile whose folder the program reads (R-784); absent for the
    /// usual folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// The session ID of Claude Code or the thread ID of Codex, when the program named it.
    pub session: Option<String>,
    pub title: String,
    pub started: chrono::DateTime<chrono::Utc>,
    /// The newest prompt; absent before the first and in older records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompted: Option<chrono::DateTime<chrono::Utc>>,
    /// The end of the newest turn; absent before the first and in older records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_ended: Option<chrono::DateTime<chrono::Utc>>,
    /// Why the thread stopped, in words for the person.
    pub ended: Option<String>,
    /// The thread stopped because nobody is signed in to its program, before its first prompt went
    /// (THR-358).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub signed_out: bool,
    /// How the program ended; absent while it runs with no request to end it, in older records, and
    /// when the runner does not know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<ProgramEnd>,
    /// The requests that wait for the person.
    pub open: Vec<Uuid>,
    /// The prompts that wait for the turn to end, oldest first (TH109, THR-196).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub queued: Vec<Queued>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub queue_paused: bool,
    /// How the last turn ended, when one ended (TH109).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_turn: Option<LastTurn>,
    /// The effort of the model, when the person chose one (TH110).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
    /// The speed of the model, when the person chose one other than the standard (TH117).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
    /// Where the thread works, read at its start (TH112).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<Workspace>,
    /// The use of tokens that the program last said (TH112). It also comes live, as a
    /// [`DriveEvent::Usage`]; the row keeps it for a client that comes later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
}

/// The folder of the threads of the daemon: `threads` below the folder of the daemon, which is
/// `ANIMA_DAEMON_HOME`, else on macOS `~/Library/Application Support/anima-daemon`, else
/// `$XDG_CONFIG_HOME/anima-daemon` or `~/.config/anima-daemon` (as `Home::locate` of the daemon).
#[must_use]
pub fn folder(env: impl Fn(&str) -> Option<String>, macos: bool) -> Option<PathBuf> {
    let daemon = if let Some(set) = env("ANIMA_DAEMON_HOME") {
        PathBuf::from(set)
    } else if macos {
        Path::new(&env("HOME")?).join("Library/Application Support/anima-daemon")
    } else if let Some(config) = env("XDG_CONFIG_HOME").filter(|dir| !dir.is_empty()) {
        Path::new(&config).join("anima-daemon")
    } else {
        Path::new(&env("HOME")?).join(".config/anima-daemon")
    };
    Some(daemon.join("threads"))
}
