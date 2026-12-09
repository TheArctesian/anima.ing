//! What a run needs of GitHub (THR-269 to THR-271, OD-THR158 A): the repository that it clones, a
//! token that can push to that one repository, the issue or comment of its event, read again, and
//! the post of its reply. The trait is
//! the port that the tests fill; [`Live`] reads through the GitHub App of the hub, with the live
//! reads of K-E1 Section 13. No text of GitHub and no token reaches a log or an error.

use std::num::NonZeroU64;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use provider_github::live::{comments, issues};

use crate::engine::sources::{self, Scheduling};
use crate::fleet::bots::{events::read::ask, trail::HUB_CLIENT};
use crate::fleet::credentials::Secret;
use crate::fleet::events::Operator;
use crate::ids::RepositoryId;
use crate::work::projects;

/// GitHub could not give what the run needs now; the trigger waits for the next round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("GitHub could not give what the run needs now")]
pub struct Unreached;

/// The repository as a run on the hub clones it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository {
    /// `owner/name`, from the record of the hub.
    pub name: String,
    pub default_branch: Option<String>,
}

/// A token that can push to one repository, and the time at which GitHub ends it (at most one
/// hour). It has no `Debug` and wipes on drop through [`Secret`].
pub struct PushToken {
    pub value: Secret,
    pub expires_at: DateTime<Utc>,
}

/// The issue or comment of an event, read again just before the run: its text and its two times, so that the
/// hub hands only text that nobody edited since the gate read it (TH198, finding 2).
#[derive(Clone, PartialEq, Eq)]
pub struct Posted {
    pub text: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Which issue or comment of GitHub an event names: a comment by its ID, or the issue or pull request that
/// was opened, by its number. A label and a failed run hand no text: the header line holds their
/// facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    Comment(u64),
    Issue(u64),
}

impl Wanted {
    /// The issue or comment of the event `key` (`comment:<id>`, `opened:<id>`) with the hub's `reference`
    /// (`issue#3`, `pull#12`); `None` for an event that hands no text.
    #[must_use]
    pub fn of(key: &str, reference: &str) -> Option<Self> {
        let digits = |text: &str| -> Option<u64> {
            let plain =
                !text.is_empty() && text.len() <= 20 && text.bytes().all(|b| b.is_ascii_digit());
            plain.then(|| text.parse().ok()).flatten()
        };
        if let Some(id) = key.strip_prefix("comment:") {
            return digits(id).map(Self::Comment);
        }
        if key.starts_with("opened:") {
            let number = reference
                .strip_prefix("issue#")
                .or_else(|| reference.strip_prefix("pull#"))?;
            return digits(number).map(Self::Issue);
        }
        None
    }
}

/// The port of GitHub for the runs.
#[async_trait]
pub trait Forge: Send + Sync {
    /// The repository `id` as a run clones it.
    async fn repository(&self, id: RepositoryId) -> Result<Repository, Unreached>;
    /// A new token that can push to `id` only.
    async fn push_token(&self, id: RepositoryId) -> Result<PushToken, Unreached>;
    /// The issue or comment `wanted` of `id`, read again; `None` when it is gone.
    async fn posted(&self, id: RepositoryId, wanted: Wanted) -> Result<Option<Posted>, Unreached>;
    /// Ends a token before its time, at the end of its run.
    async fn revoke(&self, token: PushToken);
    /// Posts `body` once as one comment on the issue or pull request `number` of `id`, as the hub
    /// (THR-270); never sent again, also after [`Unreached`].
    async fn reply(&self, id: RepositoryId, number: u64, body: &str) -> Result<(), Unreached>;
}

/// The reads through the GitHub App of the hub.
pub struct Live {
    pub scheduling: Scheduling,
}

impl Live {
    async fn readable(&self, id: RepositoryId) -> Result<projects::Readable, Unreached> {
        projects::readable(&self.scheduling.pool, id)
            .await
            .ok_or(Unreached)
    }
}

#[async_trait]
impl Forge for Live {
    async fn repository(&self, id: RepositoryId) -> Result<Repository, Unreached> {
        let readable = self.readable(id).await?;
        Ok(Repository {
            name: readable.name,
            default_branch: readable.default_branch,
        })
    }

    async fn push_token(&self, id: RepositoryId) -> Result<PushToken, Unreached> {
        let readable = self.readable(id).await?;
        let external = readable
            .external_id
            .parse::<NonZeroU64>()
            .map_err(|_| Unreached)?;
        let token = sources::mint_repository_push(&self.scheduling, readable.account, external)
            .await
            .map_err(|_| Unreached)?;
        Ok(PushToken {
            value: token.value,
            expires_at: token.expires_at,
        })
    }

    async fn posted(&self, id: RepositoryId, wanted: Wanted) -> Result<Option<Posted>, Unreached> {
        let readable = self.readable(id).await?;
        let s = &self.scheduling;
        let read = match wanted {
            Wanted::Comment(comment) => {
                let request = comments::one_request(&readable.name, comment);
                ask(s, &readable, request, comments::one_parse)
                    .await
                    .map(|c| (c.body, c.created_at, c.updated_at))
            }
            Wanted::Issue(number) => {
                let request = issues::one_request(&readable.name, number);
                ask(s, &readable, request, issues::one_parse)
                    .await
                    .map(|i| (i.body.unwrap_or_default(), i.created_at, i.updated_at))
            }
        };
        match read {
            Ok((text, created_at, updated_at)) => Ok(Some(Posted {
                text,
                created_at,
                updated_at,
            })),
            Err(_) => Err(Unreached),
        }
    }

    async fn revoke(&self, token: PushToken) {
        if sources::revoke_repository_checkout(&self.scheduling.transport, &token.value)
            .await
            .is_err()
        {
            tracing::info!(
                job = "bot_runs",
                "GitHub did not revoke the token of an ended run"
            );
        }
    }

    async fn reply(&self, id: RepositoryId, number: u64, body: &str) -> Result<(), Unreached> {
        let who = (Operator::hub(), HUB_CLIENT);
        projects::post_comment(&self.scheduling, who, id, (number, body))
            .await
            .map_err(|_| Unreached)
    }
}
