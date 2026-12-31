//! Reads the pull requests of the pieces with no person at the page, so a change of one can wake the
//! lead (WKS-012). A failed read changes nothing.

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;

use crate::{
    ids::RepositoryId,
    work::{
        projects::{LivePulls, Progress},
        workstreams::{
            Error, facts, links,
            model::{Merged, Reading, Seen, Workstream},
        },
    },
};

/// One pull request is read at most this often by the hub itself.
const READ_EVERY: TimeDelta = TimeDelta::minutes(2);
/// The most reads of one round.
const READS_MAX: usize = 8;

/// GitHub could not say it now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a pull request could not be read")]
pub struct Unread;

/// The port to GitHub with no request of a person, which the wiring fills.
#[async_trait]
pub trait Pulls: Send + Sync {
    /// What GitHub says now of the pull request; `None` when it has none with this number.
    async fn now(&self, repository: RepositoryId, number: i32) -> Result<Option<Seen>, Unread>;
}

#[async_trait]
impl Pulls for LivePulls {
    async fn now(&self, repository: RepositoryId, number: i32) -> Result<Option<Seen>, Unread> {
        let Ok(number) = u64::try_from(number) else {
            return Ok(None);
        };
        let read = LivePulls::now(self, repository, number).await;
        let progress = read.map_err(|_| Unread)?;
        Ok(progress.map(|(progress, checks_failed)| match progress {
            Progress::Open { clean: false } if checks_failed => Seen::Failed,
            Progress::Open { clean } => Seen::Open { ready: clean },
            Progress::Closed => Seen::Closed,
            Progress::Merged {
                base,
                into_default,
                commit,
            } => Seen::Merged(Merged {
                base,
                into_default,
                commit,
            }),
        }))
    }
}

/// Reads the pull requests that are due, the oldest read first, and stores each new fact.
pub(super) async fn refresh(
    db: &PgPool,
    pulls: &dyn Pulls,
    workstreams: impl Iterator<Item = &Workstream>,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let mut due: Vec<_> = workstreams.flat_map(facts::questions).collect();
    due.retain(|one| one.linked.seen_at.is_none_or(|at| now - at >= READ_EVERY));
    due.sort_by_key(|one| one.linked.seen_at);
    for one in due.into_iter().take(READS_MAX) {
        // A read that failed counts too, so it does not keep the others from their turn.
        let read = pulls.now(one.repository, one.linked.number).await;
        let seen = read.ok().flatten();
        let reading = Reading {
            piece: one.piece,
            before: one.linked.revision,
            seen: seen.filter(|seen| one.linked.seen.as_ref() != Some(seen)),
        };
        let mut tx = db.begin().await?;
        links::see(&mut tx, one.of, &[reading], now).await?;
        tx.commit().await?;
    }
    Ok(())
}
