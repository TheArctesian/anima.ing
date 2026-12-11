//! A new thread as a start call names it.

use std::path::{Path, PathBuf};

use agent_threads::control::{RunState, ThreadRow, Workspace};
use agent_threads::drive::{ClaudeUsageScope, Effort, Launch, Mode, Model, Program, SessionStart};
use uuid::Uuid;

use super::super::accounts::{STANDARD, profiles};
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
        None => codex,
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
    /// The handle of the account profile; the default of the program when `None` (R-784).
    pub profile: Option<String>,
}

/// The worktree of a new thread.
#[derive(Clone, Debug)]
pub(in crate::threads::runner) struct NewWorktree {
    /// The branch to start from; `HEAD` of the project when `None`.
    pub base: Option<String>,
}

impl NewThread {
    /// The new thread of a start call; `None` for a different call, and for a start that asks
    /// Codex to plan first, which Codex cannot do (TH105).
    pub(in crate::threads::runner) fn of(action: agent_threads::control::Action) -> Option<Self> {
        let (action, managed_id) = match action {
            agent_threads::control::Action::StartManaged { thread, start }
                if !thread.is_nil()
                    && matches!(
                        &*start,
                        agent_threads::control::Action::Start {
                            worktree: false,
                            ..
                        }
                    ) =>
            {
                (*start, Some(thread))
            }
            action => (action, None),
        };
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
                profile,
            } if !(program == Program::Codex && mode == Mode::Plan) => Some(Self {
                managed_id,
                delegation: None,
                side_chat: None,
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
                worktree: worktree.then_some(NewWorktree { base }),
                profile,
            }),
            _ => None,
        }
    }

    /// The id that the start names: the managed thread's, or the child's of a delegation.
    pub(in crate::threads::runner) fn named_id(&self) -> Option<Uuid> {
        self.managed_id
            .or(self.delegation.map(|identity| identity.child))
    }

    /// The program of this thread as it starts in a new session `id` from `path`.
    fn launch(&self, id: Uuid, path: &Path) -> Result<Launch, Refusal> {
        let model = self
            .model
            .as_deref()
            .map(Model::new)
            .transpose()
            .map_err(|_| Refusal::BadValue)?;
        Ok(Launch {
            program: self.program,
            path: path.to_owned(),
            mode: self.mode,
            model,
            effort: self.effort,
            session: SessionStart::New(id),
        })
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
        let launch = new.launch(id, path)?;
        let invocation = launch.invocation().map_err(|_| Refusal::BadValue)?;
        let named = new.profile.as_deref();
        let profile = self.profiles.chosen(new.program, named)?.cloned();
        // The folder of the profile, by the variable of the program only (R-784).
        let env = profiles::bound(
            self.start_environment(id, path, new.program)?,
            profile.as_ref(),
        );
        let delegated_from = new.delegation.map(|identity| identity.parent);
        let local = new.managed_id.is_none() || delegated_from.is_some();
        let local_worktree =
            local && new.side_chat.is_none() && self.git.terminal_folder(id, &folder).is_some();
        let row = ThreadRow {
            provider_address: new.provider_address,
            preview_files: false,
            lineage: new.side_chat.as_ref().map(|side| side.lineage.clone()),
            side_chat_capable: new.side_chat_capable,
            delegated_from,
            can_delegate: local_worktree
                && delegated_from.is_none()
                && new.program == Program::Codex
                && new.provider_address.is_none(),
            local_terminal_capable: local_worktree,
            id,
            program: new.program,
            folder: folder.clone(),
            mode: new.mode,
            model: launch.model.as_ref().map(|model| model.as_str().to_owned()),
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
            profile: profile.map(|profile| profile.handle),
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
