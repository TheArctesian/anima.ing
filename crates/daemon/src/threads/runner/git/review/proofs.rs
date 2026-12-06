//! Repository, registration and patch identity for the Viewed marker.

use std::sync::OnceLock;

use agent_threads::git::Changes;
use agent_threads::git::workspace::{self, ViewScope, ViewState, Viewable};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use super::{Mark, RepositoryReview};
use crate::threads::runner::thread::Review;

const MOST_PATH_BYTES: usize = 1_024;
const PROOF_CHARS: usize = 86;
pub(super) type PatchDigest = [u8; 32];

#[derive(Clone, Copy)]
pub(in crate::threads::runner::git) struct ReviewScope<'a> {
    pub(in crate::threads::runner::git) thread: Uuid,
    pub(in crate::threads::runner::git) scope: ViewScope,
    pub(in crate::threads::runner::git) repository: Option<&'a RepositoryReview>,
}

pub(super) fn viewable(scope: ReviewScope<'_>, changes: &Changes, marks: &[Mark]) -> Vec<Viewable> {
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
            let state = match marks.iter().find(|mark| matches(&scope, mark, &file.path)) {
                Some(mark) if mark.digest == digest => ViewState::Viewed,
                Some(_) => ViewState::Changed,
                None => ViewState::Unviewed,
            };
            let tag = proof_mac(scope, &file.path, &digest)?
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

pub(in crate::threads::runner::git) fn accepted_scoped(
    scope: ReviewScope<'_>,
    path: &str,
    encoded: &str,
) -> Option<PatchDigest> {
    if !valid_path(path) || encoded.len() != PROOF_CHARS {
        return None;
    }
    let proof: [u8; 64] = URL_SAFE_NO_PAD.decode(encoded).ok()?.try_into().ok()?;
    let digest: PatchDigest = proof[..32].try_into().ok()?;
    proof_mac(scope, path, &digest)?
        .verify_slice(&proof[32..])
        .ok()?;
    Some(digest)
}

fn valid_path(path: &str) -> bool {
    !path.is_empty() && path.len() <= MOST_PATH_BYTES
}

/// A proof can only authorize the exact patch shown by this runner’s person-side preview.
fn proof_mac(scope: ReviewScope<'_>, path: &str, digest: &PatchDigest) -> Option<Hmac<Sha256>> {
    static KEY: OnceLock<Option<[u8; 32]>> = OnceLock::new();
    let key = KEY
        .get_or_init(|| {
            let mut bytes = [0_u8; 32];
            getrandom::fill(&mut bytes).ok().map(|()| bytes)
        })
        .as_ref()?;
    let mut mac = Hmac::<Sha256>::new_from_slice(key).ok()?;
    mac.update(b"anima-workspace-viewed-v1\0");
    mac.update(
        &serde_json::to_vec(&(scope.thread, scope.scope, scope.repository, path, digest)).ok()?,
    );
    Some(mac)
}

pub(super) fn matches(scope: &ReviewScope<'_>, mark: &Mark, path: &str) -> bool {
    mark.scope == scope.scope && mark.path == path && mark.repository.as_ref() == scope.repository
}

pub(in crate::threads::runner) fn reviewed_repository(
    context: (Uuid, ViewScope, RepositoryReview),
    result: &mut workspace::Outcome,
    (marks, review): (&[Mark], &Review),
) {
    if let workspace::Outcome::Ready {
        changes,
        viewed,
        comments,
        commentable,
        ..
    } = result
    {
        let (thread, scope, repository) = context;
        *viewed = viewable(
            ReviewScope {
                thread,
                scope,
                repository: Some(&repository),
            },
            changes,
            marks,
        );
        *comments = review.shown(scope, Some(&repository), changes);
        *commentable = !changes.truncated;
    }
}
