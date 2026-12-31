//! The K1 roots of workstreams (contracts/schema.graphql; WKS-001 to WKS-010, WKS-022 to WKS-024,
//! WKS-030 to WKS-032, task WK3). Any token reads. Only the person changes ([`changes`]).

mod changes;
mod error;
mod input;
mod types;

pub use self::changes::{Mutation, StopMutation};
pub(super) use self::error::to_graphql;

use async_graphql::{Context, ID, Object, Result};

use self::{error::bad_id, types::Workstream};
use super::facts;
use crate::{api_errors::pool, fleet::access::Authenticated, ids::WorkstreamId};

fn workstream_id(field: &'static str, id: &ID) -> Result<WorkstreamId> {
    id.parse().map_err(|_| bad_id(field))
}

#[derive(Default)]
pub struct Query;

#[Object(name = "WorkstreamQuery")]
impl Query {
    /// Each workstream, the ones that wait for the person first. Any token.
    #[graphql(guard = "Authenticated")]
    async fn workstreams(&self, ctx: &Context<'_>) -> Result<Vec<Workstream>> {
        let mut workstreams = super::list(pool(ctx)?).await.map_err(to_graphql)?;
        facts::refresh(ctx, &mut workstreams).await?;
        let activity = facts::activity(pool(ctx)?, &workstreams).await;
        let activity = activity.map_err(to_graphql)?;
        // The sort is stable, so the newest change stays first in each half.
        workstreams.sort_by_key(|workstream| !facts::waits(workstream, &activity));
        Ok(workstreams
            .into_iter()
            .map(|workstream| Workstream::shown(workstream, &activity))
            .collect())
    }

    /// Null when no workstream has this ID. Any token.
    #[graphql(guard = "Authenticated")]
    async fn workstream(&self, ctx: &Context<'_>, id: ID) -> Result<Option<Workstream>> {
        let id = workstream_id("id", &id)?;
        let found = super::get(pool(ctx)?, id).await.map_err(to_graphql)?;
        let mut workstreams: Vec<_> = found.into_iter().collect();
        facts::refresh(ctx, &mut workstreams).await?;
        let activity = facts::activity(pool(ctx)?, &workstreams).await;
        let activity = activity.map_err(to_graphql)?;
        let found = workstreams.pop();
        Ok(found.map(|workstream| Workstream::shown(workstream, &activity)))
    }
}
