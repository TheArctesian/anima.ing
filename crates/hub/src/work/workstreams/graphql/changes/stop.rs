//! `stopWorkstream` (WKS-029, WKS-057). Person only, as each change of a workstream.

use async_graphql::{Context, ID, Object, Result, SimpleObject};
use uuid::Uuid;

use super::{finish, person, shown};
use crate::{
    api_errors::begin,
    fleet::access::Authenticated,
    work::workstreams::{
        self,
        graphql::{error::to_graphql, types::Workstream, workstream_id},
        trail,
    },
};

#[derive(SimpleObject)]
struct WorkstreamStop {
    workstream: Workstream,
    stopped_thread_ids: Vec<ID>,
    waiting_thread_ids: Vec<ID>,
    not_stopped_thread_ids: Vec<ID>,
}

#[derive(Default)]
pub struct StopMutation;

#[Object(name = "WorkstreamStopMutation")]
impl StopMutation {
    /// Pauses a workstream and stops each thread that the hub started for it (WKS-029).
    #[graphql(guard = "Authenticated")]
    async fn stop_workstream(&self, ctx: &Context<'_>, id: ID) -> Result<WorkstreamStop> {
        let now = person(ctx)?;
        let id = workstream_id("id", &id)?;
        let mut tx = begin(ctx).await?;
        let stopped = workstreams::stop(&mut tx, id, now).await;
        let stopped = stopped.map_err(to_graphql)?;
        let entry = trail::stopped(&stopped);
        let answer = WorkstreamStop {
            workstream: shown(&mut tx, stopped.workstream).await?,
            stopped_thread_ids: ids(stopped.stopped),
            waiting_thread_ids: ids(stopped.waiting),
            not_stopped_thread_ids: ids(stopped.not_stopped),
        };
        finish(ctx, tx, entry).await?;
        Ok(answer)
    }
}

fn ids(threads: Vec<Uuid>) -> Vec<ID> {
    threads.into_iter().map(ID::from).collect()
}
