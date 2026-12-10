//! The session files of Claude Code and Codex of this user, on this computer (THR-003,
//! THR-007): only the names below, never a link, and never a settings or credential file of
//! the programs. A folder on the way from the home folder to a session file must be a real
//! folder, and a session file must belong to this user and have one name (no hard link). This
//! is the command's face of `agent_threads::sessions::files`, which the daemon shares (TH202),
//! and the retained history of a session.
//!
//! - `.claude/projects/<project>/<id>.jsonl`: the session `<id>` (sub-agents are not threads);
//! - `.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`: a Codex thread, named inside the file.

mod claude_history;
mod codex_history;
mod retained;

pub use claude_history::retained_claude;
pub use codex_history::retained_codex;
pub use retained::RetainedSession;

pub use agent_threads::sessions::files::{SessionFile, find, glance, open_no_link, read};
