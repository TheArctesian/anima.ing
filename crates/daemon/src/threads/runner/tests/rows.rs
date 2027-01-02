//! The row of a thread that the tests of the runner start from.

use std::path::PathBuf;

use agent_threads::control::{RunState, ThreadRow};
use agent_threads::drive::{Mode, Program};
use uuid::Uuid;

/// A new row of `program` in `/w`, starting, with nothing else set.
pub(in crate::threads::runner) fn row(program: Program) -> ThreadRow {
    ThreadRow {
        preview_files: false,
        provider_address: None,
        lineage: None,
        parent: None,
        tree_held: None,
        tree_limit: None,
        side_chat_capable: false,
        local_terminal_capable: false,
        id: Uuid::nil(),
        program,
        folder: PathBuf::from("/w"),
        mode: Mode::FullAccess,
        model: None,
        state: RunState::Starting,
        session: None,
        title: String::new(),
        started: chrono::DateTime::UNIX_EPOCH,
        prompted: None,
        turn_ended: None,
        ended: None,
        signed_out: false,
        end: None,
        open: Vec::new(),
        queued: Vec::new(),
        queue_paused: false,
        last_turn: None,
        effort: None,
        speed: None,
        workspace: None,
        usage: None,
        profile: None,
    }
}
