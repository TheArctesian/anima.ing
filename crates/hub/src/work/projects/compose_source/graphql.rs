//! The K1 roots of an application source (R-760): the query is names only and open to
//! a read key, as `codeDirectory` is; the three mutations take a login or browser token only
//! (D-23, R-100). No MCP tool changes a source or returns the file text.

use std::sync::Arc;

use async_graphql::{Context, ID, InputObject, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

mod applied;
mod install;

use self::install::from_repository;
use super::{
    Error,
    applying::{self, By, Parts},
    model::{Follow, Source},
    reading::{self, Unread},
    store,
};
use crate::{
    api_errors::{
        ErrorCode, FieldError, begin, coded, commit, internal, invalid, pool, schema_dependency,
    },
    clock::Clock,
    fleet::{
        access::{Authenticated, operator_only},
        credentials::Vault,
        events::{
            ActorKind, AuditAction, AuditTarget, Bus, ClientAddr, Severity, Source as EventSource,
            TokenKind, Trail, TrailEntry,
        },
    },
    work::{
        containers::graphql::ApplicationApplyRequest,
        jobs,
        projects::{forge, on},
    },
};

/// Where the Compose file of a managed application comes from (K1).
#[derive(SimpleObject)]
#[graphql(name = "ApplicationSource")]
pub(super) struct SourceView {
    application_id: ID,
    repository: ID,
    path: String,
    /// The followed branch; null when PINNED.
    branch: Option<String>,
    /// The commit of the last apply that was queued from this source.
    commit: String,
    follow: Follow,
    /// A newer commit of the branch that is not applied.
    pending: Option<String>,
    /// Why `pending` waits even under AUTO: `RULES_REFUSED`, `NEW_VARIABLE` or `HISTORY_REWRITTEN`.
    held: Option<String>,
    checked_at: Option<DateTime<Utc>>,
    /// Fixed words; never a provider reply.
    problem: Option<String>,
}

impl From<Source> for SourceView {
    fn from(source: Source) -> Self {
        Self {
            application_id: ID(source.application.to_string()),
            repository: ID(source.repository.to_string()),
            path: source.path,
            branch: source.branch.filter(|_| source.follow != Follow::Pinned),
            commit: source.commit,
            follow: source.follow,
            pending: source.pending,
            held: source.held.map(|held| held.code().to_owned()),
            checked_at: source.checked_at,
            problem: source.problem,
        }
    }
}

#[derive(InputObject)]
#[graphql(name = "ApplicationSourceInput")]
pub(super) struct SourceInput {
    device_id: ID,
    /// The application ID of a previous apply, to update that application.
    application_id: Option<ID>,
    repository: ID,
    path: String,
    /// A branch, or a commit of 40 hexadecimal digits.
    #[graphql(name = "ref")]
    git_ref: String,
    #[graphql(default_with = "Follow::Pinned")]
    follow: Follow,
    environment_file: Option<String>,
    #[graphql(default = true)]
    pull: bool,
    #[graphql(default = true)]
    keep_previous: bool,
}

fn bad(field: &'static str, words: &'static str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, words)])
}

fn unread(error: Unread) -> async_graphql::Error {
    match error {
        Unread::NotFound => coded(error.words(), ErrorCode::NotFound),
        Unread::NotText => bad("path", error.words()),
        Unread::Unreachable | Unread::Unusable => coded(error.words(), ErrorCode::Unavailable),
    }
}

fn failed(error: Error) -> async_graphql::Error {
    match error {
        Error::Queue(jobs::Error::Invalid(words)) => coded(words, ErrorCode::Conflict),
        error => internal(error),
    }
}

/// The operator of a login or browser token, and where the request came from.
fn signed_in(ctx: &Context<'_>, root: &str) -> Result<jobs::Asker> {
    let identity = operator_only(ctx, root)?;
    let operator = identity
        .operator()
        .filter(|operator| operator.actor.kind() == ActorKind::User)
        .filter(|operator| {
            matches!(
                operator.actor.token(),
                Some(TokenKind::Login | TokenKind::Browser)
            )
        })
        .ok_or_else(|| {
            coded(
                "A login or browser session is required.",
                ErrorCode::Forbidden,
            )
        })?;
    Ok((operator.clone(), *schema_dependency::<ClientAddr>(ctx)?))
}

fn parts<'a>(ctx: &Context<'a>) -> Result<Parts<'a>> {
    Ok(Parts {
        db: pool(ctx)?,
        bus: schema_dependency::<Bus>(ctx)?,
        vault: schema_dependency::<Vault>(ctx)?,
        clock: schema_dependency::<Arc<dyn Clock>>(ctx)?.as_ref(),
    })
}

fn application(id: &ID) -> Result<Uuid> {
    id.parse::<Uuid>()
        .map_err(|_| bad("applicationId", "Enter a valid application ID."))
}

/// One audit entry and one event for a source: the application and the follow mode, never the
/// path or a file (LOG-007).
/// The source of an application that is still installed on its machine.
async fn installed_source(db: &sqlx::PgPool, application: Uuid) -> Result<Source> {
    let source = store::one(db, application)
        .await
        .map_err(internal)?
        .ok_or_else(|| coded("No application source has this ID.", ErrorCode::NotFound))?;
    if !applying::installed(db, &source).await.map_err(failed)? {
        return Err(coded("The application was removed.", ErrorCode::NotFound));
    }
    Ok(source)
}

fn entry(source: &Source, words: &str) -> TrailEntry {
    TrailEntry {
        source: EventSource::Hub,
        severity: Severity::Info,
        device: None,
        message: format!("The Compose source of an application {words}."),
        action: AuditAction::Update,
        target: AuditTarget::Device(source.device),
        change: json!({
            "application": source.application.to_string(),
            "repository": source.repository.to_string(),
            "follow": source.follow.as_str(),
            "commit": source.commit,
        }),
    }
}

#[derive(Default)]
pub struct Query;

#[Object(name = "ApplicationSourceQuery")]
impl Query {
    /// Where the Compose file of a managed application comes from; null when it was not applied from a repository. Names only: open to a read key.
    #[graphql(guard = "Authenticated")]
    async fn application_source(
        &self,
        ctx: &Context<'_>,
        application_id: ID,
    ) -> Result<Option<SourceView>> {
        let db = on(ctx).await?;
        let found = store::one(db, application(&application_id)?)
            .await
            .map_err(internal)?;
        Ok(found.map(SourceView::from))
    }

    /// Last settled repository Apply for the exact device and current saved repository and path.
    #[graphql(guard = "Authenticated")]
    async fn application_applied_source(
        &self,
        ctx: &Context<'_>,
        application_id: ID,
        device_id: ID,
    ) -> Result<Option<applied::AppliedSource>> {
        applied::read(ctx, (application_id, device_id)).await
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "ApplicationSourceMutation")]
impl Mutation {
    /// Read the Compose file at one commit of a project repository and queue it as a managed apply; a branch is read as the commit at its head. Login or browser token only (D-23, R-100).
    async fn queue_application_apply_from_repository(
        &self,
        ctx: &Context<'_>,
        input: SourceInput,
    ) -> Result<ApplicationApplyRequest> {
        let asker = signed_in(ctx, "queueApplicationApplyFromRepository")?;
        from_repository(ctx, input, asker).await
    }

    /// PINNED, REVIEW or AUTO. AUTO lets anyone who can push to the branch choose what the machine runs, within its rules. Login or browser token only (D-23, R-100).
    async fn set_application_follow(
        &self,
        ctx: &Context<'_>,
        application_id: ID,
        follow: Follow,
    ) -> Result<SourceView> {
        let asker = signed_in(ctx, "setApplicationFollow")?;
        let db = on(ctx).await?;
        let application = application(&application_id)?;
        let source = installed_source(db, application).await?;
        if follow != Follow::Pinned && source.branch.is_none() {
            return Err(coded(
                "This source names a commit, not a branch: it can only stay pinned.",
                ErrorCode::Conflict,
            ));
        }
        let trail = Trail::new(
            schema_dependency::<Bus>(ctx)?,
            asker,
            parts(ctx)?.clock.now(),
        );
        let mut tx = begin(ctx).await?;
        let set = store::set_follow(&mut tx, application, follow, trail.now)
            .await
            .map_err(internal)?
            .ok_or_else(|| coded("No application source has this ID.", ErrorCode::NotFound))?;
        trail
            .write(
                &mut tx,
                entry(&set, &format!("was set to {}", follow.as_str())),
            )
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(set.into())
    }

    /// Apply the commit that waits as pending, by that commit, never by the branch. Login or browser token only (D-23, R-100).
    async fn apply_pending_source(
        &self,
        ctx: &Context<'_>,
        application_id: ID,
    ) -> Result<ApplicationApplyRequest> {
        let asker = signed_in(ctx, "applyPendingSource")?;
        let db = on(ctx).await?;
        let source = installed_source(db, application(&application_id)?).await?;
        let pending = source
            .pending
            .clone()
            .ok_or_else(|| coded("No newer commit waits.", ErrorCode::Conflict))?;
        let target = forge::target(ctx, &ID(source.repository.to_string())).await?;
        let live = forge::live(ctx)?;
        let text = reading::file_at(&live, &target, (&source.path, &pending))
            .await
            .map_err(unread)?;
        applying::at_commit(parts(ctx)?, &source, (&pending, text), By::Operator(asker))
            .await
            .map_err(failed)?
            .ok_or_else(|| coded("The source changed. Read it again.", ErrorCode::Conflict))?
            .try_into()
            .map_err(internal)
    }
}
