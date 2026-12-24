//! A2t. A standalone query schema for disposable tests only. The Hub never registers it.

mod tests;

use std::sync::Arc;

use async_graphql::{Context, ID, InputObject, Object, Result, SimpleObject};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, coded, internal, schema_dependency},
    clock::Clock,
    engine::extensions,
    fleet::{
        access::{self, Authenticated, Identity, TokenKind, operator_only},
        events::ActorKind,
        metrics,
    },
    ids::{OperatorId, TokenId},
    work::{
        jobs,
        projects::{Observed, staging_lookup},
    },
};

struct Query;

#[derive(InputObject)]
struct ProjectStagingSelector {
    binding_id: ID,
    revision: i32,
    review_id: ID,
}

#[derive(SimpleObject)]
struct ProjectStagingBinding {
    binding_id: ID,
    revision: i32,
    review_id: ID,
    project_id: ID,
    service_id: ID,
    environment: &'static str,
    application_id: ID,
    device_id: ID,
}

type Selector = (Uuid, i32, Uuid);

fn canonical(value: &ID) -> Option<Uuid> {
    let id = value.parse::<Uuid>().ok()?;
    (!id.is_nil() && id.to_string() == value.as_str()).then_some(id)
}

fn denied() -> async_graphql::Error {
    coded(
        "Use the reviewing operator's current sign-in.",
        ErrorCode::Forbidden,
    )
}

fn reviewer<'a>(ctx: &Context<'a>) -> Result<(&'a Identity, OperatorId)> {
    let caller = operator_only(ctx, "projectStagingBinding")?;
    let operator = caller
        .operator()
        .filter(|op| {
            op.actor.kind() == ActorKind::User
                && matches!(
                    caller.kind(),
                    TokenKind::Browser | TokenKind::Login | TokenKind::CommandLine
                )
        })
        .ok_or_else(denied)?;
    Ok((caller, operator.id))
}

#[Object]
impl Query {
    #[graphql(guard = "Authenticated")]
    async fn project_staging_binding(
        &self,
        ctx: &Context<'_>,
        input: ProjectStagingSelector,
    ) -> Result<Option<ProjectStagingBinding>> {
        let caller = reviewer(ctx)?;
        let ProjectStagingSelector {
            binding_id,
            revision,
            review_id,
        } = input;
        let (Some(binding), Some(review)) = (canonical(&binding_id), canonical(&review_id)) else {
            return Ok(None);
        };
        if revision < 1 {
            return Ok(None);
        }
        let selected = (binding, revision, review);
        let Some(snapshot) = observe(ctx, caller, selected).await? else {
            return Ok(None);
        };
        tests::interleave(ctx).await;
        // A new snapshot closes a revocation or replacement between assembly and publication.
        if observe(ctx, caller, selected).await?.as_ref() != Some(&snapshot) {
            return Ok(None);
        }
        let row = snapshot.row;
        Ok(Some(ProjectStagingBinding {
            binding_id,
            revision,
            review_id,
            project_id: ID(row.project.to_string()),
            service_id: ID(row.service.to_string()),
            environment: "staging",
            application_id: ID(row.application.to_string()),
            device_id: ID(row.device.to_string()),
        }))
    }
}

#[derive(PartialEq)]
struct Snapshot {
    row: Observed,
    parent: Option<TokenId>,
    deadline: chrono::DateTime<chrono::Utc>,
}

async fn observe(
    ctx: &Context<'_>,
    (identity, owner): (&Identity, OperatorId),
    selector: Selector,
) -> Result<Option<Snapshot>> {
    let db = schema_dependency::<PgPool>(ctx)?;
    let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?;
    let mut tx = db.begin().await.map_err(internal)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    extensions::require_on(&mut *tx, extensions::PROJECTS)
        .await
        .map_err(extensions::Error::into_graphql)?;
    let (parent, expiry) = identity
        .staging_session(&mut tx, clock.now())
        .await
        .map_err(internal)?
        .ok_or_else(denied)?;
    let Some(row) = staging_lookup(&mut tx, owner, selector)
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    // A2ad binds the linked inspection to the exact registering browser.
    // The earlier standalone A2t fixture has no browser registration.
    if let Some(expected) = row.browser {
        let actual = match identity.kind() {
            TokenKind::CommandLine => parent,
            TokenKind::Browser => Some(identity.hosting_requester()),
            _ => None,
        };
        if actual != Some(expected) {
            return Ok(None);
        }
    }
    if !jobs::staging_installation(&mut tx, row.application, row.device, row.installation)
        .await
        .map_err(internal)?
    {
        return Ok(None);
    }
    let Some(daemon) =
        metrics::staging_enrollment(&mut tx, row.device, row.enrollment, clock.now())
            .await
            .map_err(internal)?
    else {
        return Ok(None);
    };
    tx.commit().await.map_err(internal)?;
    let deadline = expiry.map_or(daemon, |end| end.min(daemon));
    if clock.now() >= deadline {
        return Ok(None);
    }
    Ok(Some(Snapshot {
        row,
        parent,
        deadline,
    }))
}
