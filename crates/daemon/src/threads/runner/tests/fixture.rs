use super::{Mode, PathBuf, Program, RunState, ThreadRow, Uuid};

pub(super) fn row(program: Program) -> ThreadRow {
    ThreadRow {
        preview_files: false,
        provider_address: None,
        lineage: None,
        delegated_from: None,
        can_delegate: false,
        writable_fork: None,
        writable_fork_capable: false,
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
        ended: None,
        open: Vec::new(),
        queued: Vec::new(),
        queue_paused: false,
        last_turn: None,
        effort: None,
        speed: None,
        workspace: None,
        usage: None,
    }
}
