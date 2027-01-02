//! A new thread as a start call names it.

use std::path::{Path, PathBuf};

use agent_threads::control::{ProviderAddress, RunState, ThreadRow, Workspace};
use agent_threads::drive::{ClaudeUsageScope, Effort, Launch, Mode, Model, Program, SessionStart};
use uuid::Uuid;

use super::super::accounts::{STANDARD, profiles};
use super::super::codex::Codex;
use super::super::thread::Thread;
use super::super::{Runner, login};
use super::SideChatStart;
use super::acp_mode;
use super::chosen_folder;
use crate::threads::wire;
use agent_threads::control::Refusal;

mod again;
pub(in crate::threads::runner) use again::Again;

pub(super) fn thread_for_start(new: &NewThread, row: ThreadRow, codex: Option<Codex>) -> Thread {
    let codex = codex.map(|codex| match &new.side_chat {
        Some(side) => codex.for_side_chat(side.source.clone()),
        None => codex,
    });
    let mut thread = Thread::new(row, new.effort, codex);
    thread.named_copy.clone_from(&new.program_path);
    if new.managed_id.is_none()
        && new.side_chat.is_none()
        && new.provider_address.is_none()
        && new.program == Program::ClaudeCode
    {
        thread.set_claude_usage_scope(ClaudeUsageScope::Fresh(thread.row.id));
    }
    if new.managed_id.is_none()
        && new.side_chat.is_none()
        && new.provider_address.is_none()
        && new.program.holds(new.mode)
    {
        thread.preview_root = super::super::calls::PreviewRoot::find(&thread.row.folder);
        thread.row.preview_files = thread.preview_root.is_some();
    }
    thread
}

/// A new thread as the client named it.
pub(in crate::threads::runner) struct NewThread {
    pub managed_id: Option<Uuid>,
    pub side_chat: Option<SideChatStart>,
    pub side_chat_capable: bool,
    pub tree: TreeStart,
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
    /// The stopped thread whose prompt this one sends (THR-358).
    pub again: Option<Again>,
}

/// The place of a new thread in a tree of threads (THR-066, THR-069).
#[derive(Clone, Debug, Default)]
pub(in crate::threads::runner) struct TreeStart {
    /// The thread whose agent starts this one with the tools of its tree.
    pub parent: Option<Uuid>,
    /// The file of the MCP server of the tree of a Claude Code thread; the runner sets it just
    /// before the start.
    pub mcp_config: Option<PathBuf>,
    /// The checks of "done" that the brief of the child names (THR-202).
    pub done: Vec<agent_threads::tree::DoneCheck>,
}

/// The worktree of a new thread.
#[derive(Clone, Debug)]
pub(in crate::threads::runner) struct NewWorktree {
    /// The branch to start from; `HEAD` of the project when `None`.
    pub base: Option<String>,
}

impl NewThread {
    // The hub origin is never read for a direct workspace runtime.
    pub(in crate::threads::runner) fn direct(model: String) -> ProviderAddress {
        ProviderAddress::Local {
            origin: "http://127.0.0.1:1".into(),
            model,
        }
    }

    fn split_route(
        managed: Option<Uuid>,
        provider: Option<ProviderAddress>,
        model: Option<String>,
    ) -> (Option<ProviderAddress>, Option<String>) {
        if managed.is_some()
            && provider.is_none()
            && model
                .as_deref()
                .is_some_and(anima_cli::model_address::agent::direct::reserved)
        {
            (model.map(Self::direct), None)
        } else {
            (provider, model)
        }
    }

    fn route(&self) -> Option<wire::Route> {
        self.provider_address.as_ref().map(|route| match route {
            agent_threads::control::ProviderAddress::Relay => wire::Route::Vendor(self.program),
            agent_threads::control::ProviderAddress::Local { origin, model } => {
                wire::Route::Local {
                    program: self.program,
                    origin: origin.clone(),
                    model: model.clone(),
                }
            }
        })
    }

    pub(super) fn validate_local(&self, origin: &str, model: &str) -> Result<(), Refusal> {
        (matches!(self.program, Program::ClaudeCode | Program::Codex)
            && (self.managed_id.is_none()
                || (self.mode == Mode::Ask
                    && origin == "http://127.0.0.1:1"
                    && anima_cli::model_address::agent::direct::builtin_target(model).is_some()))
            && self.speed.is_none()
            && self.effort.is_none()
            && self.model.is_none()
            && self.side_chat.is_none()
            && origin.len() <= 2048
            && anima_cli::hub::Origin::parse(origin).is_ok()
            && !model.trim().is_empty()
            && model.len() <= 255
            && !model.chars().any(char::is_control))
        .then_some(())
        .ok_or(Refusal::BadValue)
    }

    /// The start of its program, by the closed list of flags (THR-040).
    fn launch(&self, id: Uuid, path: &Path, model: Option<Model>) -> Launch {
        Launch {
            program: self.program,
            path: path.to_owned(),
            mode: self.mode,
            model,
            effort: self.effort,
            session: SessionStart::New(id),
            mcp_config: self.tree.mcp_config.clone(),
        }
    }

    /// The new thread of a start call; `None` for a different call, and for a mode that the
    /// program cannot hold (THR-214), as Codex cannot plan first (TH105).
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
            } if program.holds(mode) => {
                let (provider_address, model) =
                    Self::split_route(managed_id, provider_address, model);
                Some(Self {
                    managed_id,
                    side_chat: None,
                    tree: TreeStart::default(),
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
                    again: None,
                })
            }
            _ => None,
        }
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
        super::hook_files::checked(new.program, new.mode, &folder)?;
        acp_mode::measured(new.program, new.mode, self.silence.version(path))?;
        let model = new.model.as_deref().map(Model::new).transpose();
        let model = model.map_err(|_| Refusal::BadValue)?;
        let launch = new.launch(id, path, model.clone());
        let invocation = launch.invocation().map_err(|_| Refusal::BadValue)?;
        let profile = (self.profiles.chosen(new.program, new.profile.as_deref())?).cloned();
        // The folder of the profile, by the variable of the program only (R-784).
        let env = profiles::bound(
            self.start_environment(id, path, new.program)?,
            profile.as_ref(),
        );
        let env = acp_mode::with_variables((new.program, new.mode), Some(&folder), env);
        let row = ThreadRow {
            provider_address: new.provider_address.clone(),
            preview_files: false,
            lineage: new.side_chat.as_ref().map(|side| side.lineage.clone()),
            parent: new.tree.parent,
            tree_held: None,
            tree_limit: None,
            side_chat_capable: new.side_chat_capable,
            local_terminal_capable: new.managed_id.is_none()
                && new.side_chat.is_none()
                && self.git.terminal_folder(id, &folder).is_some(),
            id,
            program: new.program,
            folder: folder.clone(),
            mode: new.mode,
            model: shown_model(
                new.provider_address.as_ref(),
                model.as_ref().map(agent_threads::drive::Model::as_str),
            ),
            state: RunState::Starting,
            session: None,
            title: String::new(),
            started: chrono::Utc::now(),
            prompted: None,
            turn_ended: None,
            ended: None,
            signed_out: false,
            end: None,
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
            relay: new.route(),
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
        let env = login::taken(program, login::with_folder_of(self.env.clone(), path));
        let mut env = super::private_tmp::with_tmp(env, &tmp);
        #[cfg(target_os = "linux")]
        crate::workspace_auth::bind(program, &mut env).map_err(|_| Refusal::Profile {
            said: "Reconnect the provider in this workspace before starting Code.".to_owned(),
        })?;
        if program == Program::ClaudeCode {
            env.extend(
                login::CLAUDE_VARIABLES.map(|(name, value)| (name.to_owned(), value.to_owned())),
            );
        }
        Ok(env)
    }
}

#[cfg(test)]
mod tests;

/// The model that the row names: that of the local route, else the one that the person chose.
fn shown_model(
    route: Option<&agent_threads::control::ProviderAddress>,
    chosen: Option<&str>,
) -> Option<String> {
    match route {
        Some(agent_threads::control::ProviderAddress::Local { model, .. }) => Some(model.clone()),
        _ => chosen.map(str::to_owned),
    }
}
