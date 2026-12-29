//! `botRuns` (THR-296, task TH234; K1): how each run of a bot ended. It holds IDs, times and fixed
//! words, and the trigger as `botTriggers` shows it (THR-280).

use async_graphql::{Context, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::{
    super::{
        RunQuery,
        model::{Run, RunReason, RunResult},
        run_page,
    },
    cursor,
    error::{bad_id, to_graphql},
    page_end, page_size,
    types::BotTrigger,
};
use crate::{api_errors::pool, fleet::access::Authenticated, paging::PageEnd};

/// One run of a bot.
#[derive(SimpleObject)]
struct BotRun {
    id: ID,
    bot: ID,
    trigger: Option<BotTrigger>,
    thread: Option<ID>,
    device_id: Option<ID>,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    result: Option<RunResult>,
    reason: Option<RunReason>,
}

impl From<Run> for BotRun {
    fn from(run: Run) -> Self {
        let (ended_at, reason) = run.end.unzip();
        Self {
            id: ID(run.id.to_string()),
            bot: ID(run.bot.to_string()),
            trigger: run.trigger.map(Into::into),
            thread: run.thread.map(|thread| ID(thread.to_string())),
            device_id: run.device.map(|device| ID(device.to_string())),
            started_at: run.started_at,
            ended_at,
            result: reason.map(RunReason::result),
            reason,
        }
    }
}

#[derive(SimpleObject)]
struct BotRunPage {
    nodes: Vec<BotRun>,
    page_info: PageEnd,
}

#[derive(Default)]
pub struct Query;

#[Object(name = "BotRunQuery")]
impl Query {
    /// How each run of one bot ended, newest first, with the active one (THR-296). Any token.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn bot_runs(
        &self,
        ctx: &Context<'_>,
        bot: ID,
        result: Option<RunResult>,
        #[graphql(default = 20)] first: i32,
        after: Option<String>,
    ) -> Result<BotRunPage> {
        let query = RunQuery {
            bot: bot.parse().map_err(|_| bad_id("bot"))?,
            result,
            first: page_size(first)?,
            after: after.as_deref().map(cursor).transpose()?,
        };
        let (runs, has_next_page) = run_page(pool(ctx)?, &query).await.map_err(to_graphql)?;
        let last = runs.last().map(|last| (last.started_at, last.id));
        Ok(BotRunPage {
            nodes: runs.into_iter().map(Into::into).collect(),
            page_info: page_end(last, has_next_page),
        })
    }
}
