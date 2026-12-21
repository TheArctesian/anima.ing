mod application_work;
mod builders;
mod change;
mod configuration;
mod follow;
mod history_summary;
mod view;

use async_graphql::{Context, ID, Object, Result};
use daemon_core::wire::StopReason;

use sqlx::PgPool;

use super::store::{admin, history};
use super::{Asker, Job, Queue};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    fleet::{
        access::{Authenticated, operator_only, person_only},
        events::{Bus, ClientAddr},
    },
    ids::{JobId, ProjectId},
};

pub use change::Mutation;
pub(crate) use view::WorkJob;
pub(crate) use view::WorkJobState;

use view::{WorkJobDetail, WorkJobPage};

#[derive(Default)]
pub struct Query;

#[Object(name = "JobsQuery")]
impl Query {
    #[graphql(guard = "Authenticated")]
    async fn mac_test_builders(&self, ctx: &Context<'_>) -> Result<builders::MacTestBuilders> {
        builders::read(ctx).await
    }

    #[graphql(guard = "Authenticated")]
    async fn container_follow_status(
        &self,
        ctx: &Context<'_>,
        request_id: ID,
    ) -> Result<Option<follow::ContainerFollowReceipt>> {
        follow::status(ctx, request_id).await
    }

    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 declares four independent list arguments plus context"
    )]
    async fn jobs(
        &self,
        ctx: &Context<'_>,
        #[graphql(default_with = "Some(50)")] first: Option<i32>,
        after: Option<String>,
        state: Option<WorkJobState>,
        project_id: Option<ID>,
    ) -> Result<WorkJobPage> {
        let first = first.unwrap_or(50);
        let limit = usize::try_from(first)
            .ok()
            .filter(|value| (1..=100).contains(value))
            .ok_or_else(|| bad("first"))?;
        let after = after.as_deref().map(view::cursor).transpose()?;
        let project = project_id
            .map(|id| id.parse::<ProjectId>().map_err(|_| bad("projectId")))
            .transpose()?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let rows = admin::page(
            &mut tx,
            i64::from(first) + 1,
            after,
            (state.map(WorkJobState::word), project),
        )
        .await
        .map_err(internal)?;
        let page = view::page(&mut tx, rows, limit).await?;
        tx.commit().await.map_err(internal)?;
        Ok(page)
    }

    /// The work of one application, newest first (HOST-036). Login or browser token only.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 fixes the argument list of Query.applicationWork"
    )]
    async fn application_work(
        &self,
        ctx: &Context<'_>,
        application_id: ID,
        #[graphql(default_with = "Some(20)")] first: Option<i32>,
        after: Option<String>,
        #[graphql(default_with = "Some(false)")] include_back: Option<bool>,
    ) -> Result<application_work::ApplicationWorkConnection> {
        operator_only(ctx, "applicationWork")?;
        let application = application_id
            .parse::<uuid::Uuid>()
            .map_err(|_| bad("applicationId"))?;
        let first = first.unwrap_or(20);
        let limit = usize::try_from(first)
            .ok()
            .filter(|value| (1..=100).contains(value))
            .ok_or_else(|| bad("first"))?;
        let after = after.as_deref().map(view::cursor).transpose()?;
        let mut conn = pool(ctx)?.acquire().await.map_err(internal)?;
        let rows = history::work(
            &mut conn,
            application,
            include_back.unwrap_or(false),
            (i64::from(first) + 1, after),
        )
        .await
        .map_err(internal)?;
        application_work::page(rows, limit)
    }

    /// The bounded history of a currently granted application and machine pair (H82).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 declares the exact pair and independent page arguments"
    )]
    async fn application_history_summary(
        &self,
        ctx: &Context<'_>,
        application_id: ID,
        device_id: ID,
        #[graphql(default_with = "Some(20)")] first: Option<i32>,
        after: Option<String>,
        #[graphql(default_with = "Some(false)")] include_back: Option<bool>,
    ) -> Result<Option<history_summary::ApplicationHistorySummaryConnection>> {
        history_summary::read(
            ctx,
            (application_id, device_id),
            (first, after),
            include_back.unwrap_or(false),
        )
        .await
    }

    /// The recorded declaration of one exact installed application and device (H89).
    #[graphql(guard = "Authenticated")]
    async fn managed_application_config(
        &self,
        ctx: &Context<'_>,
        application_id: ID,
        device_id: ID,
    ) -> Result<Option<configuration::ManagedApplicationConfig>> {
        configuration::read(ctx, (application_id, device_id)).await
    }

    #[graphql(guard = "Authenticated")]
    async fn job(&self, ctx: &Context<'_>, id: ID) -> Result<Option<WorkJobDetail>> {
        let id = id.parse::<JobId>().map_err(|_| bad("id"))?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let include_log = ctx.look_ahead().field("log").exists();
        let mut detail = view::detail(&mut tx, id, include_log).await?;
        tx.commit().await.map_err(internal)?;
        if person_only(ctx).is_err()
            && let Some(found) = detail.as_mut()
        {
            found.hide_apply_log();
        }
        Ok(detail)
    }
}

/// The K1 `WorkJob` of `job`, as `jobs` reads it.
///
/// # Errors
/// An internal error when the database cannot be read.
pub(crate) async fn work_job(db: &PgPool, job: Job) -> Result<WorkJob> {
    let mut conn = db.acquire().await.map_err(internal)?;
    view::work(&mut conn, job).await
}

fn queue<'a>(ctx: &Context<'a>) -> Result<Queue<'a>> {
    Ok(Queue {
        db: pool(ctx)?,
        bus: schema_dependency::<Bus>(ctx)?,
    })
}

fn asker(ctx: &Context<'_>) -> Result<Asker> {
    let person = person_only(ctx)?
        .operator()
        .ok_or_else(|| coded("Person login required.", ErrorCode::Forbidden))?;
    Ok((person.clone(), *schema_dependency::<ClientAddr>(ctx)?))
}

fn bad(field: &'static str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, "Invalid work value.")])
}

async fn stop(ctx: &Context<'_>, id: JobId) -> Result<bool> {
    let asker = asker(ctx)?;
    let now = schema_dependency::<std::sync::Arc<dyn crate::clock::Clock>>(ctx)?.now();
    super::stop(queue(ctx)?, (id, StopReason::Operator), asker, now)
        .await
        .map(|job| job.is_some())
        .map_err(internal)
}
