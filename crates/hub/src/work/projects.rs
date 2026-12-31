//! The operator's projects (XP-02; PRO-001 to PRO-004, PRO-006, PRJ-001, PRJ-016).
//!
//! Text from GitHub is stored as given and never interpreted or logged. Only `bots` imports this
//! one, for the project of a repository, the repository that its events come from, the reply
//! of a run and the reads of an import; wiring registers the intake and merges [`graphql`].

mod browse;
mod code;
mod compose_source;
mod forge;
pub mod graphql;
mod groups;
mod history;
mod import;
mod intake;
mod issues;
mod model;
mod page;
mod proposals;
mod pull_requests;
mod slug;
mod store;
#[cfg(test)]
pub(crate) use store::staging::{Observed, lookup as staging_lookup, register_service};
#[cfg(test)]
mod tests;
mod workflows;

use std::sync::Arc;

use async_graphql::{Context, Error as GraphQlError};

pub use self::compose_source::{FOLLOW_EVERY, Following, follow_sources};
pub use self::forge::{KeyChanges, RequestReads};
pub(crate) use self::issues::exists as issue_exists;
pub use self::pull_requests::{LivePulls, MergeMethod};
pub(crate) use self::pull_requests::{Progress, linked as linked_pull_request};
pub(super) use self::store::reads::{checkout_identity, locked_checkout_matches};
use chrono::{DateTime, Utc};
use source_exchange::{Change, Number, RepositoryName, Settled, Text};
use sqlx::{PgConnection, PgPool};

use crate::{
    api_errors::{ErrorCode, coded, internal, pool},
    engine::{
        extensions::{self, PROJECTS},
        sources::{self, Intake},
    },
    fleet::events::{ClientAddr, Operator},
    ids::{ProjectId, RepositoryId, SourceAccountId},
};

/// The intake the sources engine feeds with what GitHub lists (K-E1 Section 3).
#[must_use]
pub fn intake() -> Arc<dyn Intake> {
    Arc::new(intake::RepositoryIntake)
}

/// The project of a repository; `None` when no repository has this ID. A bot of Code names a
/// repository of its project (OD-THR143, task TH189).
///
/// # Errors
/// The database error.
pub(crate) async fn project_of_repository(
    db: impl sqlx::PgExecutor<'_>,
    repository: RepositoryId,
) -> Result<Option<ProjectId>, sqlx::Error> {
    store::project_of_repository(db, repository).await
}

/// A repository with its project, for a caller that lets an agent name one.
#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub(crate) struct ProjectRepository {
    pub id: RepositoryId,
    pub project: ProjectId,
    /// `owner/name`, as GitHub gave it.
    pub name: String,
}

/// At most `most` repositories of `projects`: the ones of `first`, then the ones that the source
/// still lists and that are in use, then the others. It gives each one for which
/// [`project_of_repository`] gives one of `projects` (the lead of a workstream, WKS-014).
///
/// # Errors
/// The database error.
pub(crate) async fn repositories_of(
    db: impl sqlx::PgExecutor<'_>,
    projects: &[ProjectId],
    first: &[RepositoryId],
    most: u32,
) -> Result<Vec<ProjectRepository>, sqlx::Error> {
    store::repositories_of(db, projects, first, most).await
}

/// The project of the repository that a K8 repository name `host/owner/name` names; `None` when
/// the hub knows no such repository, or for a host that is not GitHub. A start of a session
/// names its project so (Section 6.16.1, task TH208).
///
/// # Errors
/// The database error.
pub(crate) async fn project_of_repository_name(
    db: &PgPool,
    name: &str,
) -> Result<Option<ProjectId>, sqlx::Error> {
    let Some(full_name) = name.strip_prefix("github.com/") else {
        return Ok(None);
    };
    if full_name.split('/').count() != 2 {
        return Ok(None);
    }
    store::project_of_repository_name(db, full_name).await
}

/// The project and the repository of the GitHub repository `host/owner/name` (the K8 repository
/// rule): the worktree of a session on the hub (THR-271, TH210).
///
/// # Errors
/// The database error.
pub(crate) async fn repository_of_name(
    db: &PgPool,
    name: &str,
) -> Result<Option<(ProjectId, RepositoryId)>, sqlx::Error> {
    let Some(full_name) = name.strip_prefix("github.com/") else {
        return Ok(None);
    };
    if full_name.split('/').count() != 2 {
        return Ok(None);
    }
    store::repository_of_name(db, full_name).await
}

/// Whether a project has this ID (PRO-001; a bot of Code names one, task TH189).
///
/// # Errors
/// The database error.
pub(crate) async fn project_exists(db: &PgPool, project: ProjectId) -> Result<bool, sqlx::Error> {
    store::project_exists(db, project).await
}

/// A repository that the hub can read now through its GitHub App (K-E1 Section 13).
#[derive(Clone, Debug)]
pub(crate) struct Readable {
    /// The source account whose installation reads it.
    pub account: SourceAccountId,
    /// `owner/name`, which the provider checks again before it builds a path.
    pub name: String,
    /// GitHub's numeric ID of the repository, as digits.
    pub external_id: String,
    /// The default branch that the hub last read; the base of the branch of a bot's run (THR-271).
    pub default_branch: Option<String>,
}

/// The repository `id` when Projects is on and the repository can be read now, for a caller
/// with no request: the reader of the events of bots of Code (task TH191). `None` while
/// Projects is off, or the repository is unknown, left out, gone or not connected, or the
/// database cannot be read; the next round asks again.
pub(crate) async fn readable(db: &PgPool, id: RepositoryId) -> Option<Readable> {
    extensions::require_on(db, PROJECTS).await.ok()?;
    let target = forge::reached(db, id).await.ok()?;
    Some(Readable {
        account: target.account,
        name: target.name,
        external_id: target.external_id,
        default_branch: target.default_branch,
    })
}

/// The engine's parts for one more live read of GitHub in this GraphQL request, counted against
/// its budget (K-E1 Section 13.1): the import of bots of Code reads a repository through the App
/// of the hub so (THR-292, task TH222).
///
/// # Errors
/// `UNAVAILABLE` once the request has asked GitHub as often as it may.
pub(crate) fn live_read(ctx: &Context<'_>) -> Result<sources::Scheduling, GraphQlError> {
    forge::live(ctx)
}

/// GitHub did not make a comment that the hub posted by itself, or the hub could not record it.
/// Fixed words: never the text, the repository or a reply of GitHub (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the comment was not made on GitHub, or not recorded")]
pub(crate) struct Uncommented;

/// Posts `body` once as one comment on the issue or pull request `number` of the repository
/// `id`, through the GitHub App of the hub, for `who` with no request: the reply of a run of a bot
/// (THR-270; K-E1 Sections 13.2 and 13.6). The change keeps the sync's reserve, goes at the pace
/// of the account and is never sent again; what GitHub answered is recorded as each change is.
/// Nothing is sent while Projects is off or the repository cannot be reached now, or for a body
/// that is not a K-E1 `Text`.
///
/// # Errors
/// [`Uncommented`] when GitHub did not make the comment, or when its record failed twice.
pub(crate) async fn post_comment(
    s: &sources::Scheduling,
    who: (Operator, ClientAddr),
    id: RepositoryId,
    (number, body): (u64, &str),
) -> Result<(), Uncommented> {
    extensions::require_on(&s.pool, PROJECTS)
        .await
        .map_err(|_| Uncommented)?;
    let target = forge::reached(&s.pool, id).await.map_err(|_| Uncommented)?;
    let change = Change::AddIssueComment {
        repository: RepositoryName::parse(&target.name).map_err(|_| Uncommented)?,
        number: Number::new(number).map_err(|_| Uncommented)?,
        body: Text::parse(body).map_err(|_| Uncommented)?,
    };
    let sent = forge::send_as((s.clone(), sources::Reserve::Kept), who, &target, &change).await;
    match sent {
        Ok(Settled::Done(_)) => Ok(()),
        _ => Err(Uncommented),
    }
}

/// Why a projects operation failed. Fixed words: never a repository name or a record.
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("no repository has this ID")]
    NoRepository,
    #[error("no resource has this ID")]
    NoResource,
    #[error("no project has this ID")]
    NoProject,
    #[error("no project group has this ID")]
    NoGroup,
    #[error("a project group has this name")]
    GroupNameTaken,
    #[error("the resource is already confirmed")]
    AlreadyConfirmed,
    #[error("the next sync could not be requested")]
    Sync(#[source] sources::Error),
}

impl Error {
    /// `NOT_FOUND` or `CONFLICT` for what the operator can act on; `INTERNAL` with no detail
    /// otherwise (K7, API-010).
    #[must_use]
    fn into_graphql(self) -> GraphQlError {
        match self {
            Self::NoRepository => coded("No repository has this ID.", ErrorCode::NotFound),
            Self::NoResource => coded("No resource has this ID.", ErrorCode::NotFound),
            Self::NoProject => coded("No project has this ID.", ErrorCode::NotFound),
            Self::NoGroup => coded("No project group has this ID.", ErrorCode::NotFound),
            Self::GroupNameTaken => coded(
                "A project group already has this name.",
                ErrorCode::Conflict,
            ),
            Self::AlreadyConfirmed => {
                coded("This resource is already confirmed.", ErrorCode::Conflict)
            }
            other => internal(other),
        }
    }
}

/// The pool, once Projects is on; `CONFLICT` while it is off (EXT-002).
async fn on<'a>(ctx: &Context<'a>) -> async_graphql::Result<&'a PgPool> {
    let db = pool(ctx)?;
    extensions::require_on(db, PROJECTS)
        .await
        .map_err(extensions::Error::into_graphql)?;
    Ok(db)
}

/// Makes the resources of `project` match the signs of its repositories that are not left
/// out: adds found proposals, removes found ones whose last sign went, never touches a
/// confirmed one (PRO-003, PRO-004). Returns whether anything changed.
async fn restate(
    conn: &mut PgConnection,
    project: ProjectId,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let held = store::signs::held(conn, project).await?;
    let signs = store::signs::of_project(conn, project).await?;
    let plan = proposals::reconcile(&signs, &held);
    store::signs::propose(conn, project, &plan.add, now).await?;
    store::signs::withdraw(conn, &plan.drop).await?;
    Ok(!plan.add.is_empty() || !plan.drop.is_empty())
}
