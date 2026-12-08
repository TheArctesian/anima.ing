mod application_work;
mod change;
mod view;

use async_graphql::{Context, ID, MergedObject, Object, Result};
use daemon_core::wire::StopReason;

use super::store::{admin, history};
use super::{Asker, Queue};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    fleet::{
        access::{Authenticated, operator_only, person_only},
        events::{Bus, ClientAddr},
    },
    ids::JobId,
};

use view::{WorkJobDetail, WorkJobPage, WorkJobState};

/// The job roots and the device lease roots of the work route, under the one name the schema
/// merges (K10, TH140).
#[derive(MergedObject, Default)]
#[graphql(name = "WorkQueries")]
pub struct Query(JobsQuery, super::device_work::graphql::Query);

/// The job changes and the device lease changes of the work route, under the one name the
/// schema merges (K10, TH140).
#[derive(MergedObject, Default)]
#[graphql(name = "WorkMutations")]
pub struct Mutation(change::Mutation, super::device_work::graphql::Mutation);

#[derive(Default)]
pub struct JobsQuery;

#[Object(name = "JobsQuery")]
impl JobsQuery {
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "K1 declares three independent paging arguments plus context"
    )]
    async fn jobs(
        &self,
        ctx: &Context<'_>,
        #[graphql(default_with = "Some(50)")] first: Option<i32>,
        after: Option<String>,
        state: Option<WorkJobState>,
    ) -> Result<WorkJobPage> {
        let first = first.unwrap_or(50);
        let limit = usize::try_from(first)
            .ok()
            .filter(|value| (1..=100).contains(value))
            .ok_or_else(|| bad("first"))?;
        let after = after.as_deref().map(view::cursor).transpose()?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let rows = admin::page(
            &mut tx,
            i64::from(first) + 1,
            after,
            state.map(WorkJobState::word),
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
        let rows = history::work(&mut conn, application, (i64::from(first) + 1, after))
            .await
            .map_err(internal)?;
        application_work::page(rows, limit)
    }

    #[graphql(guard = "Authenticated")]
    async fn job(&self, ctx: &Context<'_>, id: ID) -> Result<Option<WorkJobDetail>> {
        let id = id.parse::<JobId>().map_err(|_| bad("id"))?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let detail = view::detail(&mut tx, id).await?;
        tx.commit().await.map_err(internal)?;
        Ok(detail)
    }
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
