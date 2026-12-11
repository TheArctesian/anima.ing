//! The reads of GitHub for the events of bots: through the GitHub App of the hub, with the live
//! reads of K-E1 Section 13 (their budget, their pace and the token of the installation), each
//! read fresh and never kept (OD-THR130). No new way to sign in to GitHub.

use chrono::{DateTime, TimeDelta, Utc};
use provider_github::live::activity;
use source_exchange::{Body, Problem, Request, Response};

use super::found::{Activity, HORIZON};
use crate::engine::sources::{self, Keep, Scheduling};
use crate::fleet::bots::{
    Error,
    model::{Bot, EventKind},
    store::events::{self as store, List},
};
use crate::ids::RepositoryId;
use crate::work::projects::Readable;

/// A read starts this much before where the last one ended, for a clock of GitHub that differs
/// from the hub's and for a change that GitHub lists late; `bots.events` drops what a bot used.
pub(in crate::fleet::bots) const OVERLAP: TimeDelta = TimeDelta::minutes(5);
/// The first read of a repository looks back at most this far.
const LOOK_BACK: TimeDelta = TimeDelta::days(1);
/// A page of GitHub.
const PAGE: usize = 100;

/// Why a list was not read. Fixed words: never a reply of GitHub or a name (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(in crate::fleet::bots) enum Unread {
    #[error("GitHub could not be read now")]
    Unreachable,
    #[error("GitHub answered something that the hub cannot use")]
    Unusable,
}

/// One read: a fresh answer of status 200, parsed. A held answer of an earlier read is never
/// used, so nothing is read twice as new and nothing is missed for a stale reply.
pub(in crate::fleet::bots) async fn ask<T>(
    s: &Scheduling,
    repository: &Readable,
    request: Result<Request, Problem>,
    parse: fn(&Response<'_>) -> Result<T, Problem>,
) -> Result<T, Unread> {
    let request = request.map_err(|_| Unread::Unusable)?;
    let reply = sources::ask(s, repository.account, &request, Keep::never())
        .await
        .map_err(|_| Unread::Unreachable)?;
    if reply.stale() {
        return Err(Unread::Unreachable);
    }
    let response = reply.response();
    match (response.status, &response.body) {
        (200, Body::Read(_)) => parse(&response).map_err(|_| Unread::Unusable),
        (200, Body::TooLarge) => Err(Unread::Unusable),
        _ => Err(Unread::Unreachable),
    }
}

pub(super) async fn comments(
    s: &Scheduling,
    repository: &Readable,
    since: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<activity::Comment>, Unread> {
    let request = activity::comments_request(&repository.name, since);
    ask(s, repository, request, activity::comments_parse).await
}

pub(super) async fn opened(
    s: &Scheduling,
    repository: &Readable,
    since: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<activity::Opened>, Unread> {
    let request = activity::opened_request(&repository.name, since);
    ask(s, repository, request, activity::opened_parse).await
}

pub(super) async fn pulls(
    s: &Scheduling,
    repository: &Readable,
) -> Result<Vec<activity::PullSides>, Unread> {
    let request = activity::pulls_request(&repository.name);
    ask(s, repository, request, activity::pulls_parse).await
}

pub(super) async fn labeled(
    s: &Scheduling,
    repository: &Readable,
) -> Result<Vec<activity::Labeled>, Unread> {
    let request = activity::labels_request(&repository.name);
    ask(s, repository, request, activity::labels_parse).await
}

pub(super) async fn failed(
    s: &Scheduling,
    repository: &Readable,
) -> Result<Vec<activity::FailedRun>, Unread> {
    let request = activity::failed_runs_request(&repository.name);
    ask(s, repository, request, activity::failed_runs_parse).await
}

/// Where the next read of a list starts. A full page goes on from its newest change (at least
/// one second on, so a page of one second cannot hold the list); a page that is not full read
/// each change up to now, so the next read starts a little before now.
pub(in crate::fleet::bots) fn next_since(
    since: DateTime<Utc>,
    newest: Option<DateTime<Utc>>,
    full: bool,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    if full {
        newest.map_or(since, |newest| newest.max(since + TimeDelta::seconds(1)))
    } else {
        since.max(now - OVERLAP)
    }
}

/// Where the next read of one list of one repository starts; kept once the events of the read
/// were used, so a round that fails reads them again.
#[derive(Clone, Copy, Debug)]
pub(super) struct Moved {
    pub list: List,
    pub since: DateTime<Utc>,
}

/// What one list of the repository gave: the items that are new, and where its next read starts.
fn kept<T>(
    (list, since, now): (List, DateTime<Utc>, DateTime<Utc>),
    read: Vec<T>,
    times: fn(&T) -> (DateTime<Utc>, DateTime<Utc>),
) -> (Vec<T>, Moved) {
    let newest = read.iter().map(|item| times(item).1).max();
    let next = next_since(since, newest, read.len() >= PAGE, now);
    let new = (read.into_iter())
        .filter(|item| times(item).0 >= since - OVERLAP)
        .collect();
    (new, Moved { list, since: next })
}

/// The opened issues and pull requests since the cursor, with the sides of the newest pull
/// requests when `sides` (THR-294), and where the next read starts. `None` when a list cannot be
/// read now: then neither is used and the cursor stays, so no pull request passes unchecked.
async fn opened_since(
    s: &Scheduling,
    (repository, readable): (RepositoryId, &Readable),
    (first, now): (DateTime<Utc>, DateTime<Utc>),
    sides: bool,
) -> Result<Option<(Vec<activity::Opened>, Vec<activity::PullSides>, Moved)>, Error> {
    let since = store::cursor(&s.pool, repository, List::Opened).await?;
    let since = since.unwrap_or(first);
    let Ok(read) = opened(s, readable, since).await else {
        return Ok(None);
    };
    // After the opened list, so each pull request that it names is on the page of the sides.
    let pulls = if sides {
        match pulls(s, readable).await {
            Ok(pulls) => pulls,
            Err(_) => return Ok(None),
        }
    } else {
        Vec::new()
    };
    let (fresh, moved) = kept((List::Opened, since, now), read, |o| {
        (o.created_at, o.updated_at)
    });
    Ok(Some((fresh, pulls, moved)))
}

/// What the bots of one repository need of its activity: only the lists of the kinds that one
/// of them listens to. A list that cannot be read is left out this round, and its cursor stays.
pub(super) async fn activity(
    s: &Scheduling,
    (repository, readable): (RepositoryId, &Readable),
    bots: &[Bot],
) -> Result<(Activity, Vec<Moved>), Error> {
    let now = s.clock.now();
    let listens = |kind| bots.iter().any(|bot| bot.definition.events.contains(&kind));
    let born = bots.iter().map(|bot| bot.created_at).min().unwrap_or(now);
    let first = born.max(now - LOOK_BACK);
    let mut found = Activity {
        repository: readable.external_id.parse().ok(),
        horizon: now - HORIZON,
        ..Activity::default()
    };
    let mut cursors = Vec::new();
    if listens(EventKind::Mention) {
        let since = store::cursor(&s.pool, repository, List::Comments).await?;
        let since = since.unwrap_or(first);
        if let Ok(read) = comments(s, readable, since).await {
            let at = (List::Comments, since, now);
            let (fresh, moved) = kept(at, read, |c| (c.created_at, c.updated_at));
            found.comments = fresh;
            cursors.push(moved);
        }
    }
    let sides = listens(EventKind::PullRequestOpened);
    if listens(EventKind::Mention) || listens(EventKind::IssueOpened) || sides {
        let at = (repository, readable);
        if let Some((opened, pulls, moved)) = opened_since(s, at, (first, now), sides).await? {
            (found.opened, found.pulls) = (opened, pulls);
            cursors.push(moved);
        }
    }
    if listens(EventKind::Label) {
        found.labeled = labeled(s, readable).await.unwrap_or_default();
    }
    if listens(EventKind::FailedWorkflowRun) {
        found.failed = failed(s, readable).await.unwrap_or_default();
    }
    Ok((found, cursors))
}
