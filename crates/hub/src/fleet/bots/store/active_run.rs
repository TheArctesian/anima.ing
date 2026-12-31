//! The SQL of the active run of a bot (`bots.active_run`, THR-265, THR-279) and of its record in
//! `bots.runs` (THR-296, task TH234). The caller holds the lock of the bot's row to claim a run;
//! [`release`] is one statement.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::super::{Error, model::RunReason};
use crate::ids::{BotId, BotTriggerId, DeviceId};

/// A run that begins: its bot, its trigger and its machine.
#[derive(Clone, Copy, Debug)]
pub(in crate::fleet::bots) struct Claim {
    pub bot: BotId,
    pub run: Uuid,
    pub trigger: BotTriggerId,
    /// `None`: the hub.
    pub device: Option<DeviceId>,
}

/// Sets the active run of a bot when it has none, starts its record, and keeps when the bot last
/// ran on that machine (THR-291); `false` when a run is already active. The thread of a run on the
/// hub is the run (R-778); a node names its thread later ([`bind_thread`]).
///
/// A bot with no active run has no open record, unless an older release of the hub, which does not
/// know the records, cleared the run: that record then ends here as not recorded.
pub(in crate::fleet::bots) async fn claim(
    conn: &mut PgConnection,
    claim: Claim,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let Claim {
        bot,
        run,
        trigger,
        device,
    } = claim;
    let done = sqlx::query(
        "UPDATE bots.bots SET active_run = $2, active_device_id = $3 \
         WHERE id = $1 AND active_run IS NULL",
    )
    .bind(bot)
    .bind(run)
    .bind(device)
    .execute(&mut *conn)
    .await?;
    if done.rows_affected() != 1 {
        return Ok(false);
    }
    sqlx::query(
        "INSERT INTO bots.machine_runs (bot_id, device_id, last_run_at) VALUES ($1, $2, $3) \
         ON CONFLICT (bot_id, device_id) DO UPDATE SET last_run_at = excluded.last_run_at",
    )
    .bind(bot)
    .bind(device)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    end_left_open(&mut *conn, &[bot], now).await?;
    sqlx::query(
        "INSERT INTO bots.runs (run, bot_id, trigger_id, thread, device_id, started_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(run)
    .bind(bot)
    .bind(trigger)
    .bind(device.is_none().then_some(run))
    .bind(device)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(true)
}

/// Clears the active run of `bot` when it is still `run`, and ends its record with `reason` at
/// `now`; `false` when it was not, and then nothing changes. One statement does both, so no caller
/// can clear a run and leave its record open. A refused start has no thread.
pub(in crate::fleet::bots) async fn release(
    db: impl sqlx::PgExecutor<'_>,
    (bot, run): (BotId, Uuid),
    reason: RunReason,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let released = sqlx::query_scalar(
        "WITH freed AS ( \
             UPDATE bots.bots SET active_run = NULL, active_device_id = NULL \
             WHERE id = $1 AND active_run = $2 RETURNING id \
         ), ended AS ( \
             UPDATE bots.runs SET ended_at = greatest($3, started_at), result = $4, reason = $5, \
                 thread = CASE WHEN $4 = 'refused' THEN NULL ELSE thread END \
             FROM freed WHERE bot_id = freed.id AND run = $2 AND ended_at IS NULL \
         ) SELECT EXISTS (SELECT 1 FROM freed)",
    )
    .bind(bot)
    .bind(run)
    .bind(now)
    .bind(reason.result().as_str())
    .bind(reason.as_str())
    .fetch_one(db)
    .await?;
    Ok(released)
}

/// Each bot with an active run, and the run.
pub(in crate::fleet::bots) async fn active(db: &PgPool) -> Result<Vec<(BotId, Uuid)>, Error> {
    let rows = sqlx::query_as(
        "SELECT id, active_run FROM bots.bots WHERE active_run IS NOT NULL ORDER BY id",
    )
    .fetch_all(db)
    .await?;
    Ok(rows)
}

/// Names the thread of the trigger that a launch on a node started, and of the record of the run,
/// when the node bound the launch to a thread (K10 Section 6.5): until then the trigger names the
/// launch, and the record names no thread.
pub(in crate::fleet::bots) async fn bind_thread(
    db: &PgPool,
    launch: Uuid,
    thread: Uuid,
) -> Result<(), Error> {
    sqlx::query(
        "WITH named AS ( \
             UPDATE bots.runs SET thread = $2 WHERE run = $1 AND thread IS DISTINCT FROM $2 \
         ) UPDATE bots.triggers SET thread = $2 WHERE thread = $1 AND outcome = 'started'",
    )
    .bind(launch)
    .bind(thread)
    .execute(db)
    .await?;
    Ok(())
}

/// The bot of the open record of `run` on `device`, locked against its end.
pub(in crate::fleet::bots) async fn held_open(
    conn: &mut PgConnection,
    run: Uuid,
    device: DeviceId,
) -> Result<Option<BotId>, Error> {
    let bot = sqlx::query_scalar(
        "SELECT bot_id FROM bots.runs WHERE run = $1 AND device_id = $2 AND ended_at IS NULL \
         FOR SHARE",
    )
    .bind(run)
    .bind(device)
    .fetch_optional(conn)
    .await?;
    Ok(bot)
}

/// A bot whose records do not agree with its active run: a record is open for a run that is not
/// active, or the active run has no record. Only an older release of the hub leaves such a gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, FromRow)]
pub(in crate::fleet::bots) struct Gap {
    #[sqlx(rename = "id")]
    pub bot: BotId,
    #[sqlx(rename = "active_run")]
    pub run: Option<Uuid>,
    /// The machine of the active run; `None`: the hub.
    #[sqlx(rename = "active_device_id")]
    pub device: Option<DeviceId>,
}

/// Each bot with a [`Gap`], its row locked until the transaction ends, in the order of the IDs. A
/// claim and a release need the same lock, so the active run stays as given here.
pub(in crate::fleet::bots) async fn gaps(conn: &mut PgConnection) -> Result<Vec<Gap>, Error> {
    let gaps = sqlx::query_as(
        "SELECT b.id, b.active_run, b.active_device_id FROM bots.bots AS b \
         WHERE EXISTS (SELECT 1 FROM bots.runs AS r WHERE r.bot_id = b.id \
                       AND r.ended_at IS NULL AND r.run IS DISTINCT FROM b.active_run) \
            OR (b.active_run IS NOT NULL \
                AND NOT EXISTS (SELECT 1 FROM bots.runs AS r WHERE r.run = b.active_run)) \
         ORDER BY b.id FOR UPDATE OF b",
    )
    .fetch_all(conn)
    .await?;
    Ok(gaps)
}

/// Ends each open record of `bots` whose run is not the active run. The caller holds the locks of
/// the bots. The hub does not know how these runs ended.
pub(in crate::fleet::bots) async fn end_left_open(
    conn: &mut PgConnection,
    bots: &[BotId],
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let reason = RunReason::NotRecorded;
    sqlx::query(
        "UPDATE bots.runs AS r SET ended_at = greatest($2, r.started_at), result = $3, reason = $4 \
         FROM bots.bots AS b WHERE b.id = r.bot_id AND b.id = ANY($1) \
           AND r.ended_at IS NULL AND r.run IS DISTINCT FROM b.active_run",
    )
    .bind(bots)
    .bind(now)
    .bind(reason.result().as_str())
    .bind(reason.as_str())
    .execute(conn)
    .await?;
    Ok(())
}

/// Opens the record of the active run of `bot` when it has none, as migration 1110 does. `thread`
/// is the thread of the run, when it has one: the trigger is the started one that names the run or
/// that thread, else none. The start is the last claim of the bot on that machine, else the time of
/// the trigger, else `now`. The caller holds the lock of the bot.
pub(in crate::fleet::bots) async fn open_missing(
    conn: &mut PgConnection,
    bot: BotId,
    thread: Option<Uuid>,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO bots.runs (run, bot_id, trigger_id, thread, device_id, started_at) \
         SELECT b.active_run, b.id, t.id, $2, b.active_device_id, \
                coalesce(m.last_run_at, t.at, $3) \
         FROM bots.bots AS b \
         LEFT JOIN LATERAL ( \
             SELECT id, at FROM bots.triggers WHERE bot_id = b.id AND outcome = 'started' \
               AND thread IN (b.active_run, $2) ORDER BY at DESC, id DESC LIMIT 1 \
         ) AS t ON true \
         LEFT JOIN bots.machine_runs AS m \
             ON m.bot_id = b.id AND m.device_id IS NOT DISTINCT FROM b.active_device_id \
         WHERE b.id = $1 AND b.active_run IS NOT NULL \
         ON CONFLICT DO NOTHING",
    )
    .bind(bot)
    .bind(thread)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}
