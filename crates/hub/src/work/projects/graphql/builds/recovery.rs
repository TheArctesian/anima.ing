//! A2r looks up the existing submission in a single read-only snapshot.
use super::{BuildVisibility, SourceBuild, SourceBuildInput, Target, checkout_source, request};
use crate::{
    api_errors::{ErrorCode, coded, internal},
    engine::sources,
    fleet::{
        access::{Identity, TokenKind, operator_only},
        events::ActorKind,
    },
    ids::{OperatorId, RepositoryId},
    work::{
        jobs,
        projects::{forge, on, store::reads},
    },
};
use async_graphql::{Context, Result};
use sqlx::PgConnection;

fn caller<'a>(ctx: &Context<'a>) -> Result<(&'a Identity, OperatorId)> {
    let identity = operator_only(ctx, "sourceBuildRecovery")?;
    let actor = identity
        .operator()
        .filter(|actor| {
            matches!(
                identity.kind(),
                TokenKind::Login | TokenKind::Browser | TokenKind::CommandLine
            ) && actor.actor.kind() == ActorKind::User
        })
        .ok_or_else(|| coded("Sign in as the original operator.", ErrorCode::Forbidden))?;
    if !cfg!(any(test, feature = "test-support")) {
        return Err(coded(
            "Source recovery is unavailable.",
            ErrorCode::Unavailable,
        ));
    }
    Ok((identity, actor.id))
}

pub(super) async fn read(
    ctx: &Context<'_>,
    input: &SourceBuildInput,
) -> Result<Option<SourceBuild>> {
    let (identity, operator) = caller(ctx)?;
    let Some(request_id) = input
        .request
        .as_ref()
        .and_then(|id| id.parse::<uuid::Uuid>().ok())
        .filter(|id| !id.is_nil())
    else {
        return Ok(None);
    };
    let Ok(repository) = input.repository.parse::<RepositoryId>() else {
        return Ok(None);
    };
    let mut tx = on(ctx).await?.begin().await.map_err(internal)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    crate::engine::extensions::require_on(&mut *tx, crate::engine::extensions::PROJECTS)
        .await
        .map_err(crate::engine::extensions::Error::into_graphql)?;
    let clock =
        crate::api_errors::schema_dependency::<std::sync::Arc<dyn crate::clock::Clock>>(ctx)?;
    if !crate::fleet::access::source_recovery_session(&mut tx, identity, clock.now())
        .await
        .map_err(internal)?
    {
        return Err(coded(
            "Sign in as the original operator.",
            ErrorCode::Forbidden,
        ));
    }
    let Some(target) = current(&mut tx, repository).await? else {
        return Ok(None);
    };
    let source = jobs::SourceSubmission {
        request: request_id,
        repository,
        checkout: checkout_source(&target)?,
        public_identity: super::public_identity(&target)?,
        replay: true,
    };
    let result = jobs::recover_source(&mut tx, operator, request(&target, input)?, &source)
        .await
        .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(result.map(|(id, state, attempt)| SourceBuild {
        id: id.to_string().into(),
        state: state.as_str().into(),
        attempt,
        reason: None,
    }))
}

async fn current(conn: &mut PgConnection, repository: RepositoryId) -> Result<Option<Target>> {
    let Some(row) = reads::reach(&mut *conn, repository)
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    let (Some(account), Some(private)) = (row.account_id, row.active_source_private) else {
        return Ok(None);
    };
    let standings = sources::standing(conn, &[account])
        .await
        .map_err(internal)?;
    let state = standings.first().map(|(_, standing)| *standing);
    if forge::access(row.left_out, row.gone, state) != forge::RepositoryAccess::Ready {
        return Ok(None);
    }
    Ok(Some(Target {
        repository,
        account,
        project: row.project_id,
        external_id: row.external_id,
        build_visibility: if private {
            BuildVisibility::Private
        } else {
            BuildVisibility::Public
        },
        name: row.full_name,
        home: row.html_url,
        default_branch: row.default_branch,
    }))
}
