//! Person-side workspace patches and their accepted Viewed marks (THR-219).

use std::sync::OnceLock;

use agent_threads::control::{Outcome, Refusal};
use agent_threads::git::Changes;
use agent_threads::git::workspace::{self, ViewRequest, ViewScope, ViewState, Viewable};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit as _, Mac as _};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use super::super::{Runner, record::RecordSave, socket::Caller};
use crate::threads::git::Target;

const MOST_PATH_BYTES: usize = 1_024;
const MOST_MARKS: usize = 400;
const MOST_RECORD_BYTES: usize = 4 * 1024 * 1024;
const PROOF_CHARS: usize = 86;

type PatchDigest = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::threads::runner) struct Mark {
    scope: ViewScope,
    path: String,
    digest: PatchDigest,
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
                *viewed = viewable(thread, scope, changes, &marks);
                *comments = review.shown(scope, changes);
                *commentable = !changes.truncated;
            }
            back.answer(Outcome::WorkspaceChanges { result });
        });
    }

    pub(in crate::threads::runner) fn mark_workspace_file(
        &mut self,
        request: ViewRequest,
    ) -> Outcome {
        match self.save_workspace_mark(request) {
            Ok(()) => Outcome::Ok,
            Err(why) => Outcome::Refused { why },
        }
    }

    fn save_workspace_mark(&mut self, request: ViewRequest) -> Result<(), Refusal> {
        let thread = request.thread;
        let digest =
            accepted(thread, request.scope, &request.path, &request.proof).ok_or_else(|| {
                Refusal::CannotChange {
                    said: "Refresh the diff before changing its Viewed mark.".into(),
                }
            })?;
        let stored = self.threads.get(&thread).ok_or(Refusal::UnknownThread)?;
        self.check_workspace_review(thread)?;
        let named = |mark: &Mark| mark.scope == request.scope && mark.path == request.path;
        self.check_workspace_mark_room(&stored.viewed, &request)?;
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
    ) -> Result<(), Refusal> {
        if request.viewed
            && !marks
                .iter()
                .any(|mark| mark.scope == request.scope && mark.path == request.path)
        {
            if marks.len() >= MOST_MARKS {
                return Err(Refusal::CannotChange {
                    said: "Clear a Viewed mark before adding another to this thread.".into(),
                });
            }
            let used = self
                .threads
                .values()
                .flat_map(|thread| &thread.viewed)
                .map(|mark| record_cost(&mark.path))
                .sum::<usize>();
            if used.saturating_add(record_cost(&request.path)) > MOST_RECORD_BYTES {
                return Err(Refusal::CannotChange {
                    said: "Clear some Viewed marks before adding another.".into(),
                });
            }
        }
        Ok(())
    }
}

fn viewable(thread: Uuid, scope: ViewScope, changes: &Changes, marks: &[Mark]) -> Vec<Viewable> {
    if changes.truncated {
        return Vec::new();
    }
    changes
        .files
        .iter()
        .filter_map(|file| {
            let patch = file.patch.as_ref().filter(|patch| !patch.is_empty())?;
            if file.binary || !valid_path(&file.path) {
                return None;
            }
            let digest = Sha256::digest(patch.as_bytes()).into();
            let state = match marks
                .iter()
                .find(|mark| mark.scope == scope && mark.path == file.path)
            {
                Some(mark) if mark.digest == digest => ViewState::Viewed,
                Some(_) => ViewState::Changed,
                None => ViewState::Unviewed,
            };
            let tag = proof_mac(thread, scope, &file.path, &digest)?
                .finalize()
                .into_bytes();
            let mut proof = [0_u8; 64];
            proof[..32].copy_from_slice(&digest);
            proof[32..].copy_from_slice(&tag);
            Some(Viewable {
                path: file.path.clone(),
                state,
                proof: URL_SAFE_NO_PAD.encode(proof),
            })
        })
        .collect()
}

pub(super) fn accepted(
    thread: Uuid,
    scope: ViewScope,
    path: &str,
    encoded: &str,
) -> Option<PatchDigest> {
    if !valid_path(path) || encoded.len() != PROOF_CHARS {
        return None;
    }
    let proof: [u8; 64] = URL_SAFE_NO_PAD.decode(encoded).ok()?.try_into().ok()?;
    let digest: PatchDigest = proof[..32].try_into().ok()?;
    proof_mac(thread, scope, path, &digest)?
        .verify_slice(&proof[32..])
        .ok()?;
    Some(digest)
}

/// Bounds the encoded digest, scope, and worst-case JSON escaping of the path.
fn record_cost(path: &str) -> usize {
    200 + 6 * path.len()
}

fn valid_path(path: &str) -> bool {
    !path.is_empty() && path.len() <= MOST_PATH_BYTES
}

/// A proof can only authorize the exact patch shown by this runner’s person-side preview.
fn proof_mac(
    thread: Uuid,
    scope: ViewScope,
    path: &str,
    digest: &PatchDigest,
) -> Option<Hmac<Sha256>> {
    static KEY: OnceLock<Option<[u8; 32]>> = OnceLock::new();
    let key = KEY
        .get_or_init(|| {
            let mut bytes = [0_u8; 32];
            getrandom::fill(&mut bytes).ok().map(|()| bytes)
        })
        .as_ref()?;
    let mut mac = Hmac::<Sha256>::new_from_slice(key).ok()?;
    mac.update(b"anima-workspace-viewed-v1\0");
    mac.update(&serde_json::to_vec(&(thread, scope, path, digest)).ok()?);
    Some(mac)
}
