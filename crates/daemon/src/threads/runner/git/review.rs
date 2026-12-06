//! Person-side workspace patches and their accepted Viewed marks (THR-219).

use agent_threads::control::repositories::ViewedRequest;
use agent_threads::control::{Outcome, Refusal};
use agent_threads::git::workspace::{self, ViewRequest, ViewScope};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::{Runner, record::RecordSave, socket::Caller};
use crate::threads::git::Target;
use crate::threads::git::place::Worktree;
use crate::threads::git::run::folder::FolderId;

mod proofs;
pub(in crate::threads::runner) use proofs::reviewed_repository;
use proofs::{PatchDigest, matches, viewable};
pub(super) use proofs::{ReviewScope, accepted_scoped};

const MOST_MARKS: usize = 400;
const MOST_RECORD_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::threads::runner) struct Mark {
    scope: ViewScope,
    path: String,
    digest: PatchDigest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repository: Option<RepositoryReview>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::threads::runner) struct RepositoryReview {
    repository: String,
    identity: FolderId,
}

impl RepositoryReview {
    pub(in crate::threads::runner) fn name(&self) -> &str {
        &self.repository
    }

    pub(in crate::threads::runner) fn record_cost(&self) -> usize {
        100 + 6 * self.repository.len()
    }

    pub(in crate::threads::runner) fn of(repository: &str, worktree: &Worktree) -> Option<Self> {
        Some(Self {
            repository: repository.to_owned(),
            identity: worktree.record().folder_id?,
        })
    }
}

impl Runner {
    pub(in crate::threads::runner) fn workspace_changes(
        &self,
        request: workspace::Request,
        back: Caller,
    ) {
        let thread = request.thread;
        let stored = self.threads.get(&thread);
        let repository =
            stored.and_then(|stored| self.git.repository_of(thread, &stored.row.folder));
        let marks = stored
            .filter(|stored| stored.row.lineage.is_none() && stored.row.provider_address.is_none())
            .map(|stored| (stored.viewed.clone(), stored.review.clone()));
        let engine = self.git.read_engine();
        tokio::spawn(async move {
            let mut result = match (engine, repository) {
                (_, None) => workspace::Outcome::Refused {
                    why: workspace::Refusal::NoWorktree,
                },
                (None, _) => workspace::Outcome::Refused {
                    why: workspace::Refusal::Unavailable,
                },
                (Some(engine), Some(repository)) => {
                    engine
                        .workspace_changes(
                            Target {
                                thread,
                                repository: &repository,
                            },
                            (request.scope, request.turn_end),
                        )
                        .await
                }
            };
            if let Some((marks, review)) = marks
                && let workspace::Outcome::Ready {
                    changes,
                    checkpoint,
                    viewed,
                    comments,
                    commentable,
                    ..
                } = &mut result
                && let Some(scope) = match checkpoint {
                    Some(found) => Some(ViewScope::Turn { turn: found.turn }),
                    None => ViewScope::of(request.scope),
                }
            {
                *viewed = viewable(
                    ReviewScope {
                        thread,
                        scope,
                        repository: None,
                    },
                    changes,
                    &marks,
                );
                *comments = review.shown(scope, None, changes);
                *commentable = !changes.truncated;
            }
            back.answer(Outcome::WorkspaceChanges { result });
        });
    }

    pub(in crate::threads::runner) fn mark_workspace_file(
        &mut self,
        request: ViewRequest,
    ) -> Outcome {
        match self.save_workspace_mark(request, None) {
            Ok(()) => Outcome::Ok,
            Err(why) => Outcome::Refused { why },
        }
    }

    pub(in crate::threads::runner) fn mark_repository_file(
        &mut self,
        request: ViewedRequest,
    ) -> Outcome {
        let view = request.view;
        let result = self
            .repository_review(view.thread, &request.repository)
            .and_then(|repository| self.save_workspace_mark(view, Some(repository)));
        result.map_or_else(|why| Outcome::Refused { why }, |()| Outcome::Ok)
    }

    pub(super) fn repository_review(
        &self,
        thread: Uuid,
        repository: &str,
    ) -> Result<RepositoryReview, Refusal> {
        self.check_workspace_review(thread)?;
        self.git
            .read_engine()
            .and_then(|engine| {
                engine
                    .selected_repository(Target { thread, repository })
                    .ok()
            })
            .and_then(|worktree| RepositoryReview::of(repository, &worktree))
            .ok_or_else(refresh_required)
    }

    fn save_workspace_mark(
        &mut self,
        request: ViewRequest,
        repository: Option<RepositoryReview>,
    ) -> Result<(), Refusal> {
        let thread = request.thread;
        let scope = ReviewScope {
            thread,
            scope: request.scope,
            repository: repository.as_ref(),
        };
        let digest =
            accepted_scoped(scope, &request.path, &request.proof).ok_or_else(refresh_required)?;
        let stored = self.threads.get(&thread).ok_or(Refusal::UnknownThread)?;
        self.check_workspace_review(thread)?;
        let named = |mark: &Mark| matches(&scope, mark, &request.path);
        self.check_workspace_mark_room(&stored.viewed, &request, &scope)?;
        let stored = self
            .threads
            .get_mut(&thread)
            .ok_or(Refusal::UnknownThread)?;
        let before = stored.viewed.clone();
        stored.viewed.retain(|mark| !named(mark));
        if request.viewed {
            stored.viewed.push(Mark {
                scope: request.scope,
                path: request.path,
                digest,
                repository,
            });
        }
        match self.save_record() {
            RecordSave::Synced if self.threads.contains_key(&thread) => Ok(()),
            failed => {
                if matches!(failed, RecordSave::NotInstalled)
                    && let Some(stored) = self.threads.get_mut(&thread)
                {
                    stored.viewed = before;
                }
                Err(Refusal::CannotChange {
                    said: "Anima could not confirm the Viewed mark on disk. Refresh and try again."
                        .into(),
                })
            }
        }
    }
    pub(super) fn check_workspace_review(&self, thread: Uuid) -> Result<(), Refusal> {
        let stored = self.threads.get(&thread).ok_or(Refusal::UnknownThread)?;
        let repository = self.git.repository_of(thread, &stored.row.folder);
        if stored.row.lineage.is_some()
            || stored.row.provider_address.is_some()
            || !self
                .git
                .read_engine()
                .zip(repository)
                .is_some_and(|(engine, repository)| {
                    engine.workspace_reviewable(Target {
                        thread,
                        repository: &repository,
                    })
                })
        {
            return Err(Refusal::CannotChange {
                said: "Review controls for this worktree are unavailable.".into(),
            });
        }
        Ok(())
    }

    fn check_workspace_mark_room(
        &self,
        marks: &[Mark],
        request: &ViewRequest,
        scope: &ReviewScope<'_>,
    ) -> Result<(), Refusal> {
        if request.viewed && !marks.iter().any(|mark| matches(scope, mark, &request.path)) {
            if marks.len() >= MOST_MARKS {
                return Err(Refusal::CannotChange {
                    said: "Clear a Viewed mark before adding another to this thread.".into(),
                });
            }
            let used = self
                .threads
                .values()
                .flat_map(|thread| &thread.viewed)
                .map(|mark| record_cost(&mark.path, mark.repository.as_ref()))
                .sum::<usize>();
            if used.saturating_add(record_cost(&request.path, scope.repository)) > MOST_RECORD_BYTES
            {
                return Err(Refusal::CannotChange {
                    said: "Clear some Viewed marks before adding another.".into(),
                });
            }
        }
        Ok(())
    }
}

/// Bounds the encoded digest, scope, and worst-case JSON escaping of the path.
fn record_cost(path: &str, repository: Option<&RepositoryReview>) -> usize {
    200 + 6 * path.len() + repository.map_or(0, RepositoryReview::record_cost)
}

fn refresh_required() -> Refusal {
    Refusal::CannotChange {
        said: "Refresh the diff before changing its Viewed mark.".into(),
    }
}
