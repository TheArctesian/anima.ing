//! A new thread as a start call names it.

use std::path::{Path, PathBuf};

use agent_threads::control::{RunState, ThreadRow, Workspace};
use agent_threads::drive::{ClaudeUsageScope, Effort, Launch, Mode, Model, Program, SessionStart};
use uuid::Uuid;

use super::super::accounts::STANDARD;
use super::super::codex::Codex;
use super::super::thread::Thread;
use super::super::{Runner, login};
use super::SideChatStart;
use super::chosen_folder;
use super::delegated::Identity;
use crate::threads::wire;
use agent_threads::control::Refusal;

pub(super) fn thread_for_start(new: &NewThread, row: ThreadRow, codex: Option<Codex>) -> Thread {
    let codex = codex.map(|codex| match &new.side_chat {
        Some(side) => codex.for_side_chat(side.source.clone()),
        None => match &new.writable_fork {
            Some(fork) => codex.for_writable_fork(fork.source.clone()),
            None => codex,
        },
    });
    let mut thread = Thread::new(row, new.effort, codex);
    if new.managed_id.is_none()
        && new.side_chat.is_none()
        && new.provider_address.is_none()
        && new.program == Program::ClaudeCode
    {
        thread.set_claude_usage_scope(ClaudeUsageScope::Fresh(thread.row.id));
    }
    if (new.managed_id.is_none() || thread.row.delegated_from.is_some())
        && new.side_chat.is_none()
        && new.provider_address.is_none()
        && !(new.program == Program::Codex && new.mode == Mode::Plan)
    {
        thread.preview_root = super::super::calls::PreviewRoot::find(&thread.row.folder);
        thread.row.preview_files = thread.preview_root.is_some();
    }
    thread
}

/// A new thread as the client named it.
pub(in crate::threads::runner) struct NewThread {
    pub managed_id: Option<Uuid>,
    pub delegation: Option<Identity>,
    pub side_chat: Option<SideChatStart>,
    pub writable_fork: Option<super::super::selected_forks::ForkStart>,
    pub side_chat_capable: bool,
    pub program: Program,
    pub provider_address: Option<agent_threads::control::ProviderAddress>,
    pub folder: PathBuf,
    pub mode: Mode,
    pub model: Option<String>,
    pub effort: Option<Effort>,
    /// A speed of the model (TH117).
    pub speed: Option<String>,
    pub prompt: String,
    pub program_path: Option<PathBuf>,
    /// The draft whose files go with the first prompt (TH111).
    pub draft: Option<Uuid>,
    pub attachments: Vec<Uuid>,
    /// "New worktree": the thread runs in a worktree of its own of the repository at `folder`
    /// (TC7, TH116).
    pub worktree: Option<NewWorktree>,
}

/// The worktree of a new thread.
#[derive(Clone, Debug, Default)]
pub(in crate::threads::runner) struct NewWorktree {
    /// The branch to start from; `HEAD` of the project when `None`.
    pub base: Option<String>,
    pub repositories: Vec<PathBuf>,
}

impl NewThread {
    /// The new thread of a start call; `None` for a different call, and for a start that asks
    /// Codex to plan first, which Codex cannot do (TH105).
    pub(in crate::threads::runner) fn of(action: agent_threads::control::Action) -> Option<Self> {
        let (action, managed_id, repositories) = start_scope(action)?;
        match action {
            agent_threads::control::Action::Start {
                program,
                provider_address,
                folder,
                mode,
                model,
                effort,
                speed,
                prompt,
                program_path,
                draft,
                attachments,
                worktree,
                base,
            } if !(program == Program::Codex && mode == Mode::Plan) => Some(Self {
                managed_id,
                delegation: None,
                side_chat: None,
                writable_fork: None,
                side_chat_capable: managed_id.is_none()
                    && program == Program::Codex
                    && provider_address.is_none(),
                program,
                provider_address,
                folder,
                mode,
                model,
                effort,
                speed,
                prompt,
                program_path,
                draft,
                attachments,
                worktree: worktree.then_some(NewWorktree { base, repositories }),
            }),
            _ => None,
        }
    }
}

fn start_scope(
    action: agent_threads::control::Action,
) -> Option<(agent_threads::control::Action, Option<Uuid>, Vec<PathBuf>)> {
    use agent_threads::control::Action;
    match action {
        Action::StartManaged { thread, start }
            if !thread.is_nil()
                && matches!(
                    &*start,
                    Action::Start {
                        worktree: false,
                        ..
                    }
                ) =>
        {
            Some((*start, Some(thread), Vec::new()))
        }
        Action::StartWorkspace {
            start,
            repositories,
        } if !repositories.is_empty()
            && matches!(
                &*start,
                Action::Start {
                    worktree: true,
                    program: Program::Codex,
                    provider_address: None,
                    ..
                }
            ) =>
        {
            Some((*start, None, repositories))
        }
        Action::Start { .. } => Some((action, None, Vec::new())),
        _ => None,
    }
}

impl Runner {
    /// The row of a new thread and the start for the holder: the folder that the person chose
    /// (THR-041), the program on the `PATH` of the login, the arguments of the closed list
    /// (THR-040) and the environment of the login (R-308).
    pub(in crate::threads::runner) fn prepared(
        &self,
        new: &NewThread,
        id: Uuid,
        path: &Path,
    ) -> Result<(ThreadRow, wire::Action), Refusal> {
        let folder = chosen_folder(&new.folder, self.dir.parent().unwrap_or(&self.dir))?;
        let model = new
            .model
            .as_deref()
            .map(Model::new)
            .transpose()
            .map_err(|_| Refusal::BadValue)?;
        let launch = Launch {
            program: new.program,
            path: path.to_owned(),
            mode: new.mode,
            model: model.clone(),
            effort: new.effort,
            session: SessionStart::New(id),
        };
        let invocation = launch.invocation().map_err(|_| Refusal::BadValue)?;
        let env = self.start_environment(id, path, new.program)?;
        let delegated_from = new.delegation.map(|identity| identity.parent);
        let (local_worktree, can_delegate, writable_fork_capable) =
            self.local_capabilities(new, id, (&folder, path));
        let row = ThreadRow {
            provider_address: new.provider_address,
            preview_files: false,
            lineage: new.side_chat.as_ref().map(|side| side.lineage.clone()),
            writable_fork: new.writable_fork.as_ref().map(|fork| fork.origin.clone()),
            writable_fork_capable,
            side_chat_capable: new.side_chat_capable,
            delegated_from,
            can_delegate,
            local_terminal_capable: local_worktree,
            id,
            program: new.program,
            folder: folder.clone(),
            mode: new.mode,
            model: model.as_ref().map(|model| model.as_str().to_owned()),
            state: RunState::Starting,
            session: None,
            title: String::new(),
            started: chrono::Utc::now(),
            ended: None,
            open: Vec::new(),
            queued: Vec::new(),
            queue_paused: false,
            last_turn: None,
            effort: new.effort,
            speed: new.speed.clone().filter(|speed| speed != STANDARD),
            workspace: Some(Workspace::of(&folder)),
            usage: None,
        };
        let action = wire::Action::Start {
            relay: new.provider_address.map(|_| new.program),
            thread: id.to_string(),
            program: invocation.program.to_string_lossy().into_owned(),
            args: invocation.args,
            env,
            folder: folder.to_string_lossy().into_owned(),
        };
        Ok((row, action))
    }

    fn local_capabilities(
        &self,
        new: &NewThread,
        id: Uuid,
        (folder, path): (&Path, &Path),
    ) -> (bool, bool, bool) {
        let local = new.managed_id.is_none() || new.delegation.is_some();
        let terminal =
            local && new.side_chat.is_none() && self.git.terminal_folder(id, folder).is_some();
        let local_codex =
            terminal && new.program == Program::Codex && new.provider_address.is_none();
        (
            terminal,
            local_codex && new.delegation.is_none(),
            local_codex
                && new.managed_id.is_none()
                && super::super::selected_forks::measured(self.silence.version(path)),
        )
    }

    fn start_environment(
        &self,
        id: Uuid,
        path: &Path,
        program: Program,
    ) -> Result<Vec<(String, String)>, Refusal> {
        // The `TMPDIR` of the agent is made before the thread has a seat (THR-050).
        let tmp = super::private_tmp::made(&self.dir, id).map_err(|error| {
            tracing::warn!(%error, %id, "the temporary folder of a thread could not be made");
            Refusal::FolderNotPermitted
        })?;
        let env = login::with_folder_of(self.env.clone(), path);
        let mut env = super::private_tmp::with_tmp(env, &tmp);
        if program == Program::ClaudeCode {
            env.extend(
                login::CLAUDE_VARIABLES.map(|(name, value)| (name.to_owned(), value.to_owned())),
            );
        }
        Ok(env)
    }
}
