//! A new thread in a worktree of its own (TC7 step W1, TH116): the person chose "New worktree"
//! for a repository. The runner makes the worktree away from the loop (the first one of a
//! project copies its history, which takes long), then starts the program in it. The launcher
//! knows the thread from the moment the worktree is decided, because the copy reads the
//! repository with the rights of the thread.
//!
//! I/O: starts the task that makes the worktree.

use std::path::{Path, PathBuf};

use agent_threads::control::{Refusal, ThreadRow};
use agent_threads::git::GitRefusal;
use uuid::Uuid;

use super::super::codex::Codex;
use super::super::launcher::Seat;
use super::super::launcher::read::Confinement;
use super::super::selected_forks::ForkStart;
use super::{Asking, NewThread, Runner};
use crate::threads::git::worktree::{ForkCheckpoint, Pending, Plan};
use crate::threads::git::{Engine, Target};

/// What the task that makes a worktree answers. The worktree stays only when its start passed:
/// a [`Pending`] that is dropped takes back what the engine made (THR-097).
pub(in crate::threads::runner) type WorktreeMade = (Uuid, Result<Pending, GitRefusal>);

impl Runner {
    /// Decides the thread of a start in a new worktree and makes its worktree in a task; the
    /// start goes on in [`Runner::worktree_made`].
    pub(super) fn make_worktree(&mut self, mut asking: Asking) -> Result<(), Refusal> {
        let workspace = asking.new.worktree.clone();
        let fork = asking.new.writable_fork.clone();
        if fork.is_some()
            && !super::super::selected_forks::measured(self.silence.version(&asking.path))
        {
            return Err(super::super::selected_forks::unavailable());
        }
        // A worktree is of a repository: a start with no project has none.
        if asking.new.folder.as_os_str().is_empty() {
            return Err(Refusal::BadValue);
        }
        let repositories = workspace.as_ref().map_or_else(
            || Ok(Vec::new()),
            |workspace| self.workspace_sources(&asking.new.folder, workspace.repositories.clone()),
        )?;
        // The starts that wait for a copy or a worktree count against the soft limit, before a
        // history is copied for a start that would be refused after (THR-114).
        let waiting = self.asks.open.len() + self.asks.making.len();
        self.may_start(u32::try_from(waiting).unwrap_or(u32::MAX))?;
        let worktree = |why| Refusal::Worktree { why };
        let engine = self.git.engine().map_err(worktree)?.clone();
        let id = fork
            .as_ref()
            .map(|fork| fork.child)
            .or(asking.id)
            .unwrap_or_else(Uuid::now_v7);
        self.reserve_worktree_seat(id, &asking)?;
        let project = asking.new.folder.clone();
        // The launcher keeps a coming seat only while its start is in `making`.
        asking.id = Some(id);
        self.asks.making.insert(id, asking);
        self.rights_now();
        let sender = self.asks.worktrees.clone();
        tokio::spawn(async move {
            let plan = Plan {
                thread: id,
                project: &project,
                base: workspace
                    .as_ref()
                    .and_then(|workspace| workspace.base.as_deref()),
            };
            let made = prepare_worktree(&engine, plan, &repositories, fork.as_ref()).await;
            // A runner that ended does not need the answer: the dropped worktree goes again.
            let _ = sender.send((id, made)).await;
        });
        Ok(())
    }

    fn reserve_worktree_seat(&self, id: Uuid, asking: &Asking) -> Result<(), Refusal> {
        let Some(folder) = self.git.thread_folder(id) else {
            return Err(Refusal::Worktree {
                why: GitRefusal::BadPath,
            });
        };
        let tmp = super::private_tmp::made(&self.dir, id).map_err(|error| {
            tracing::warn!(%error, %id, "the temporary folder of a thread could not be made");
            Refusal::FolderNotPermitted
        })?;
        let daemon = self.dir.parent().unwrap_or(&self.dir);
        let confinement = Confinement {
            mode: asking.new.mode,
            program: asking.new.program,
            codex: Some(asking.path.clone()),
            kept: crate::threads::notice::held_anima(&folder, daemon),
        };
        {
            let mut rights = self
                .rights
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            rights
                .coming
                .insert(id, Seat::new(folder, confinement, tmp));
            rights.copies.insert(id, asking.path.clone());
        }
        Ok(())
    }

    pub(super) fn workspace_codex_for_start(
        &mut self,
        row: &ThreadRow,
        new: &NewThread,
        path: &Path,
    ) -> Result<Option<Codex>, Refusal> {
        let count = new
            .worktree
            .as_ref()
            .map_or(0, |workspace| workspace.repositories.len());
        if count == 0 {
            return Ok(self.codex_for_start(row, new, path));
        }
        let roots = self.git.workspace_roots(row);
        if roots.len() != count
            || crate::threads::notice::held_anima(
                &row.folder,
                self.dir.parent().unwrap_or(&self.dir),
            )
            .is_some()
        {
            return Err(Refusal::FolderNotPermitted);
        }
        let mut codex = self
            .codex_for_start(row, new, path)
            .ok_or(Refusal::BadValue)?;
        codex.set_workspace_roots(roots);
        Ok(Some(codex))
    }

    fn workspace_sources(
        &self,
        primary: &Path,
        repositories: Vec<PathBuf>,
    ) -> Result<Vec<PathBuf>, Refusal> {
        if repositories.len() > agent_threads::control::MAX_PROJECTS {
            return Err(Refusal::BadValue);
        }
        let daemon = self.dir.parent().unwrap_or(&self.dir);
        repositories
            .into_iter()
            .map(|path| {
                let real = super::chosen_folder(&path, daemon)?;
                if real != path
                    || primary == path
                    || !self.projects.iter().any(|project| project.folder == path)
                {
                    return Err(Refusal::FolderNotPermitted);
                }
                Ok(path)
            })
            .collect()
    }

    /// The worktree of the thread `id` is made, or not: the start goes on in it, or is refused
    /// with the answer of the engine.
    pub(in crate::threads::runner) async fn worktree_made(&mut self, (id, made): WorktreeMade) {
        let Some(mut asking) = self.asks.making.remove(&id) else {
            return;
        };
        let back = asking.back.clone();
        let writable_fork = asking.new.writable_fork.is_some();
        // No turn and no Git action runs in the worktree before it is kept: the start is the
        // first, and a refused start takes the worktree back.
        let started = match made {
            Ok(pending) => {
                asking.new.folder = pending.made().worktree.folder().to_owned();
                if writable_fork {
                    // The recorded destination must remain available if the provider dispatch is
                    // later uncertain. The selected-fork receipt was saved before making it.
                    let made = pending.keep();
                    self.start_in(asking).await.map(|()| made)
                } else {
                    self.start_in(asking).await.map(|()| pending.keep())
                }
            }
            Err(why) => Err(Refusal::Worktree { why }),
        };
        let Err(why) = started else {
            // The seat of the thread that started takes the folder of its row.
            self.rights_now();
            return;
        };
        {
            let mut rights = self
                .rights
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            rights.coming.remove(&id);
        }
        self.rights_now();
        if writable_fork {
            self.fail_selected_fork(id);
        } else {
            self.finish_child(id, agent_threads::control::delegation::StartState::Refused);
        }
        self.note(
            super::super::log::Kind::Refusal,
            Some(id),
            super::super::calls::refusal_word(&why),
        );
        back.answer(super::super::holder_events::refused(why));
    }
}

async fn prepare_worktree(
    engine: &Engine,
    plan: Plan<'_>,
    repositories: &[PathBuf],
    fork: Option<&ForkStart>,
) -> Result<Pending, GitRefusal> {
    if let Some(fork) = fork {
        let reviewed = ForkCheckpoint {
            source: Target {
                thread: fork.origin.parent,
                repository: &fork.repository,
            },
            folder: &fork.folder,
            turn_end: fork.checkpoint.turn_end,
            commit: &fork.checkpoint.commit,
        };
        engine.fork_worktree_pending(reviewed, plan.thread).await
    } else {
        prepare_repositories(engine, plan, repositories).await
    }
}

async fn prepare_repositories(
    engine: &Engine,
    primary: Plan<'_>,
    repositories: &[PathBuf],
) -> Result<Pending, GitRefusal> {
    let thread = primary.thread;
    let plans = std::iter::once(primary)
        .chain(repositories.iter().map(|project| Plan {
            thread,
            project,
            base: None,
        }))
        .collect::<Vec<_>>();
    engine.worktree_set_pending(&plans, None).await
}
