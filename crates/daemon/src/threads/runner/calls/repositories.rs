//! Reads the explicitly selected repository of a local thread.

use std::path::Path;

use agent_threads::control::repositories::{Read, Request};
use agent_threads::control::{Outcome, Refusal};
use agent_threads::git::workspace::{self, ViewScope};
use agent_threads::git::{Scope, read::Read as GitRead};
use tokio::sync::Semaphore;
use uuid::Uuid;

use super::super::git::{Mark, RepositoryReview, reviewed_repository};
use super::super::thread::Review;
use super::super::{Caller, Runner};
use super::files::{PreviewRoot, preview_file, repository_files, search};
use crate::threads::git::place::Worktree;
use crate::threads::git::{Engine, Target};

static REPOSITORY_READS: Semaphore = Semaphore::const_new(4);

impl Runner {
    pub(super) fn workspace_repository(
        &self,
        request: Request,
        back: Caller,
    ) -> Result<(), Refusal> {
        let thread = request.thread;
        let stored = self.threads.get(&thread).ok_or(Refusal::UnknownThread)?;
        let listed = &stored.row.folder;
        if stored.row.lineage.is_some() || stored.row.provider_address.is_some() {
            return Err(unavailable());
        }
        let primary = self
            .git
            .repository_of(thread, listed)
            .ok_or_else(unavailable)?;
        let engine = self.git.read_engine().ok_or_else(unavailable)?;
        let review = match request.read {
            Read::Changes { scope: Some(_), .. } => {
                Some((stored.viewed.clone(), stored.review.clone()))
            }
            _ => None,
        };
        let listed = listed.clone();
        let private = self.dir.parent().unwrap_or(&self.dir).to_owned();
        let permit = REPOSITORY_READS.try_acquire().map_err(|_| unavailable())?;
        let runtime = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let target = Target {
                thread,
                repository: &primary,
            };
            let result = engine
                .selected_repository(target)
                .ok()
                .filter(|worktree| worktree.folder() == listed)
                .map_or_else(
                    || Err(unavailable()),
                    |_| runtime.block_on(read(&engine, request, &private, review)),
                );
            back.answer(result.unwrap_or_else(|why| Outcome::Refused { why }));
        });
        Ok(())
    }
}

async fn read(
    engine: &Engine,
    request: Request,
    private: &Path,
    review: Option<(Vec<Mark>, Review)>,
) -> Result<Outcome, Refusal> {
    let thread = request.thread;
    let repository = match &request.read {
        Read::List => return list(engine, thread),
        Read::Status { repository }
        | Read::Files { repository, .. }
        | Read::File { repository, .. }
        | Read::Changes { repository, .. }
        | Read::Search { repository, .. } => repository,
    };
    let target = Target { thread, repository };
    let worktree = engine
        .selected_repository(target)
        .map_err(|_| unavailable())?;
    let folder = worktree.folder();
    let root = worktree
        .record()
        .folder_id
        .map(PreviewRoot::registered)
        .ok_or_else(unavailable)?;
    match request.read {
        Read::Status { .. } => Ok(Outcome::GitRead {
            result: engine.read_summary(target, GitRead::Status).await,
        }),
        Read::Files { query, most, .. } => Ok(repository_files(root, folder, &query, most)),
        Read::File { path, .. } => Ok(Outcome::WorkspaceFile {
            result: preview_file(root, folder, &path, private),
        }),
        Read::Changes {
            repository,
            scope,
            turn_end,
        } => {
            let target = Target {
                thread,
                repository: &repository,
            };
            changes(engine, (target, &worktree), (scope, turn_end), review).await
        }
        Read::Search { query, .. } => Ok(search::search(root, folder, private, &query)),
        Read::List => unreachable!("list handled without a selected repository"),
    }
}

async fn changes(
    engine: &Engine,
    (target, worktree): (Target<'_>, &Worktree),
    (scope, turn_end): (Option<Scope>, Option<u64>),
    review: Option<(Vec<Mark>, Review)>,
) -> Result<Outcome, Refusal> {
    let scope = scope.unwrap_or(Scope::Uncommitted);
    let identity = RepositoryReview::of(target.repository, worktree).ok_or_else(unavailable)?;
    let mut result = engine.workspace_changes(target, (scope, turn_end)).await;
    let reviewed = match &result {
        workspace::Outcome::Ready {
            checkpoint: Some(found),
            ..
        } => Some(ViewScope::Turn { turn: found.turn }),
        _ => ViewScope::of(scope),
    };
    if let (Some(scope), Some((marks, review))) = (reviewed, review) {
        if !matches!(engine.selected_repository(target), Ok(current)
            if RepositoryReview::of(target.repository, &current).as_ref() == Some(&identity))
        {
            return Ok(Outcome::WorkspaceChanges {
                result: workspace::Outcome::Refused {
                    why: workspace::Refusal::NoWorktree,
                },
            });
        }
        reviewed_repository(
            (target.thread, scope, identity),
            &mut result,
            (&marks, &review),
        );
    }
    Ok(Outcome::WorkspaceChanges { result })
}

fn list(engine: &Engine, thread: Uuid) -> Result<Outcome, Refusal> {
    Ok(Outcome::WorkspaceRepositories {
        repositories: engine
            .workspace_repositories(thread)
            .map_err(|_| unavailable())?,
    })
}

fn unavailable() -> Refusal {
    Refusal::CannotChange {
        said: "This registered workspace repository is unavailable.".into(),
    }
}
