//! GitHub as the bot runs of task TH193 see it in a test: one repository, a push token that the
//! test can find in the frames, a count of the tokens minted and revoked (OD-THR158 A), and each
//! reply that a run posted (THR-270, task TH192).

use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

use anima_hub::{
    fleet::{
        bots::runs::{Forge, Posted, PushToken, Repository, Unreached, Wanted},
        credentials::Secret,
    },
    ids::RepositoryId,
};
use async_trait::async_trait;

use crate::hub::start;

/// The push token that this GitHub gives; a test looks for it where no secret may be.
pub(super) const GIT_TOKEN: &str = "ghs_th193pushtokensecret";

/// GitHub as the test plays it: the repository `acme/repo-1` with the branch `main`.
#[derive(Default)]
pub(super) struct Github {
    pub(super) minted: AtomicUsize,
    pub(super) revoked: AtomicUsize,
    /// Each issue or comment changed after the gate read it; else GitHub cannot be reached.
    pub(super) edited: AtomicBool,
    /// The text of each issue or comment that nobody edited, when GitHub can be reached.
    pub(super) text: Mutex<Option<String>>,
    replies: Mutex<Vec<(u64, String)>>,
}

#[async_trait]
impl Forge for Github {
    async fn repository(&self, _: RepositoryId) -> Result<Repository, Unreached> {
        Ok(Repository {
            name: "acme/repo-1".to_owned(),
            default_branch: Some("main".to_owned()),
        })
    }

    async fn push_token(&self, _: RepositoryId) -> Result<PushToken, Unreached> {
        self.minted.fetch_add(1, Ordering::SeqCst);
        Ok(PushToken {
            value: Secret::new(GIT_TOKEN.as_bytes().to_vec()),
            expires_at: start() + chrono::TimeDelta::hours(1),
        })
    }

    async fn posted(&self, _: RepositoryId, _: Wanted) -> Result<Option<Posted>, Unreached> {
        if !self.edited.load(Ordering::SeqCst) {
            let text = self.text.lock().unwrap_or_else(PoisonError::into_inner);
            return (text.clone().ok_or(Unreached)).map(|text| {
                Some(Posted {
                    text,
                    created_at: start(),
                    updated_at: start(),
                })
            });
        }
        Ok(Some(Posted {
            text: "an edited comment".to_owned(),
            created_at: start(),
            updated_at: start() + chrono::TimeDelta::minutes(5),
        }))
    }

    async fn revoke(&self, _: PushToken) {
        self.revoked.fetch_add(1, Ordering::SeqCst);
    }

    async fn reply(&self, _: RepositoryId, number: u64, body: &str) -> Result<(), Unreached> {
        self.replies
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((number, body.to_owned()));
        Ok(())
    }
}

impl Github {
    /// Each reply that the hub posted: the issue or pull request, and the body.
    pub(super) fn replies(&self) -> Vec<(u64, String)> {
        self.replies
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
