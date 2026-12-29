//! The read of the records of the runs `bots.runs` (THR-296, task TH234). `active_run` writes them.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{
    super::{
        Error, RunQuery,
        model::{Run, RunReason, RunResult, Trigger},
    },
    triggers,
};
use crate::ids::{BotId, BotTriggerId, DeviceId};

#[derive(FromRow)]
struct RunRow {
    run: Uuid,
    bot_id: BotId,
    trigger_id: Option<BotTriggerId>,
    thread: Option<Uuid>,
    device_id: Option<DeviceId>,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    result: Option<String>,
    reason: Option<String>,
}

impl RunRow {
    /// The run, with its trigger from `triggers`.
    fn into_run(self, triggers: &HashMap<BotTriggerId, Trigger>) -> Result<Run, Error> {
        let end = match (self.ended_at, self.result, self.reason) {
            (None, None, None) => None,
            (Some(at), Some(result), Some(reason)) => {
                let reason = RunReason::parse(&reason)
                    .filter(|reason| reason.result().as_str() == result)
                    .ok_or(Error::Unreadable)?;
                Some((at, reason))
            }
            _ => return Err(Error::Unreadable),
        };
        Ok(Run {
            id: self.run,
            bot: self.bot_id,
            trigger: self.trigger_id.and_then(|id| triggers.get(&id).cloned()),
            thread: self.thread,
            device: self.device_id,
            started_at: self.started_at,
            end,
        })
    }
}

/// One page of the runs of a bot, newest first, with one row more than `first` when a page
/// follows. The triggers of the page are one read.
pub(in crate::fleet::bots) async fn runs(db: &PgPool, query: &RunQuery) -> Result<Vec<Run>, Error> {
    let (after_at, after_run) = query.after.unzip();
    let rows: Vec<RunRow> = sqlx::query_as(
        "SELECT run, bot_id, trigger_id, thread, device_id, started_at, ended_at, result, reason \
         FROM bots.runs WHERE bot_id = $1 AND ($2::text IS NULL OR result = $2) \
           AND ($3::timestamptz IS NULL OR (started_at, run) < ($3, $4)) \
         ORDER BY started_at DESC, run DESC LIMIT $5",
    )
    .bind(query.bot)
    .bind(query.result.map(RunResult::as_str))
    .bind(after_at)
    .bind(after_run)
    .bind(i64::from(query.first) + 1)
    .fetch_all(db)
    .await?;
    let ids: Vec<BotTriggerId> = rows.iter().filter_map(|row| row.trigger_id).collect();
    let triggers = triggers::by_ids(db, &ids).await?;
    let triggers = triggers.into_iter().map(|one| (one.id, one)).collect();
    rows.into_iter()
        .map(|row| row.into_run(&triggers))
        .collect()
}
