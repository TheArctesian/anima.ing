//! The only SQL of the tables of the schema `bots` (K2, range 1100-1119).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor, PgPool};

use super::Error;
use super::model::{Asker, Bot, Definition, Schedule, Terms, When};
use crate::ids::BotId;

pub(in crate::fleet::bots) mod accounts;
pub(in crate::fleet::bots) mod active_run;
pub(in crate::fleet::bots) mod events;
pub(in crate::fleet::bots) mod pauses;
mod row;
pub(in crate::fleet::bots) mod run_history;
pub(in crate::fleet::bots) mod runs;
pub(in crate::fleet::bots) mod schedule;
pub(super) mod sign_in_sources;
pub(super) mod sign_ins;
pub(in crate::fleet::bots) mod triggers;

use row::Row;
pub(in crate::fleet::bots) use triggers::triggers;

const COLUMNS: &str = "id, name, program, local_model, project_id, repository_id, device_id, folder, \
    any_device, instructions, schedule_time, schedule_days, schedule_every_hours, \
    schedule_time_zone, events, workers, paused, pause_cause, pause_reason, pause_at, skipped_while_paused, active_run, \
    active_device_id, terms_at, terms_revision, terms_program, terms_device_id, terms_folder, \
    terms_any_device, revision, created_at, changed_at, account_id, \
    EXISTS (SELECT 1 FROM bots.agent_accounts AS account JOIN bots.agent_account_values AS value \
    ON value.account_id = account.id WHERE account.program = bots.bots.program \
    AND account.state <> 'needs_sign_in' AND (account.id = bots.bots.account_id \
    OR (bots.bots.account_id IS NULL AND account.is_default))) AS hub_sign_in";

async fn askers_of(
    conn: impl PgExecutor<'_>,
    bots: &[BotId],
) -> Result<Vec<(BotId, Asker)>, Error> {
    let rows: Vec<(BotId, i64, Option<String>)> = sqlx::query_as(
        "SELECT bot_id, account, login FROM bots.askers WHERE bot_id = ANY($1) ORDER BY account",
    )
    .bind(bots)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(bot, account, login)| (bot, Asker { account, login }))
        .collect())
}

fn assemble(rows: Vec<Row>, mut askers: Vec<(BotId, Asker)>) -> Result<Vec<Bot>, Error> {
    rows.into_iter()
        .map(|row| {
            let own = askers.extract_if(.., |(bot, _)| *bot == row.id);
            let own = own.map(|(_, asker)| asker).collect();
            row.into_bot(own)
        })
        .collect()
}

/// Each bot, by name.
pub(super) async fn list(db: &PgPool) -> Result<Vec<Bot>, Error> {
    let rows: Vec<Row> = sqlx::query_as(&format!("SELECT {COLUMNS} FROM bots.bots ORDER BY name"))
        .fetch_all(db)
        .await?;
    let ids: Vec<BotId> = rows.iter().map(|row| row.id).collect();
    let askers = askers_of(db, &ids).await?;
    assemble(rows, askers)
}

/// One bot; with `lock`, its row stays locked until the transaction ends.
pub(super) async fn get(
    conn: &mut PgConnection,
    id: BotId,
    lock: bool,
) -> Result<Option<Bot>, Error> {
    let suffix = if lock { " FOR UPDATE" } else { "" };
    let row: Option<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM bots.bots WHERE id = $1{suffix}"
    ))
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let askers = askers_of(&mut *conn, &[id]).await?;
    Ok(assemble(vec![row], askers)?.pop())
}

/// The time, the days, the hours and the time zone of a schedule, as their columns.
type ScheduleColumns<'a> = (
    Option<&'a str>,
    Option<Vec<&'a str>>,
    Option<i32>,
    Option<&'a str>,
);

fn schedule_columns(schedule: Option<&Schedule>) -> ScheduleColumns<'_> {
    let Some(schedule) = schedule else {
        return (None, None, None, None);
    };
    let zone = Some(schedule.time_zone.as_str());
    match &schedule.when {
        When::At { time, days } => (
            Some(time.as_str()),
            Some(days.iter().map(|day| day.as_str()).collect()),
            None,
            zone,
        ),
        When::Every { hours } => (None, None, Some(*hours), zone),
    }
}

/// Writes the definition: a new row, or a change of an existing one that clears the
/// confirmation of the terms and adds 1 to the revision (OD-THR142 C). A name that a different
/// bot has is `NameTaken`.
pub(super) async fn write_definition(
    conn: &mut PgConnection,
    (id, new): (BotId, bool),
    definition: &Definition,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let (device, folder, any_device) = definition.place.parts();
    let (time, days, hours, zone) = schedule_columns(definition.schedule.as_ref());
    let events: Vec<&str> = definition.events.iter().map(|e| e.as_str()).collect();
    let statement = if new {
        "INSERT INTO bots.bots (id, name, program, project_id, repository_id, device_id, folder, \
         instructions, schedule_time, schedule_days, schedule_every_hours, schedule_time_zone, \
         events, workers, revision, created_at, changed_at, any_device, local_model, account_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, 1, $15, $15, $16, $17, $18)"
    } else {
        "UPDATE bots.bots SET name = $2, program = $3, project_id = $4, repository_id = $5, \
         device_id = $6, folder = $7, instructions = $8, schedule_time = $9, schedule_days = $10, \
         schedule_every_hours = $11, schedule_time_zone = $12, events = $13, workers = $14, \
         terms_at = NULL, terms_revision = NULL, terms_program = NULL, terms_device_id = NULL, \
         terms_folder = NULL, terms_any_device = false, revision = revision + 1, \
         changed_at = $15, any_device = $16, local_model = $17, account_id = $18 WHERE id = $1"
    };
    let written = sqlx::query(statement)
        .bind(id)
        .bind(&definition.name)
        .bind(definition.program.as_str())
        .bind(definition.project)
        .bind(definition.repository)
        .bind(device)
        .bind(folder)
        .bind(&definition.instructions)
        .bind(time)
        .bind(days)
        .bind(hours)
        .bind(zone)
        .bind(events)
        .bind(definition.workers)
        .bind(now)
        .bind(any_device)
        .bind(&definition.local_model)
        .bind(definition.account)
        .execute(conn)
        .await;
    match written {
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => Err(Error::NameTaken),
        other => other.map(drop).map_err(Error::from),
    }
}

/// Pauses or resumes; a resume sets the count of skipped triggers (THR-279) and the count of runs that
/// failed in a row (THR-297) to 0.
pub(super) async fn set_paused(
    conn: &mut PgConnection,
    id: BotId,
    paused: bool,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE bots.bots SET paused = $2, \
         pause_cause = CASE WHEN $2 THEN pause_cause END, \
         pause_reason = CASE WHEN $2 THEN pause_reason END, \
         pause_at = CASE WHEN $2 THEN pause_at END, \
         failures_from = CASE WHEN $2 THEN failures_from ELSE $3 END, \
         skipped_while_paused = CASE WHEN $2 THEN skipped_while_paused ELSE 0 END, \
         revision = revision + 1, changed_at = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(paused)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Replaces "Who may ask"; an account that stays keeps the login that the hub saw.
pub(super) async fn set_askers(
    conn: &mut PgConnection,
    id: BotId,
    accounts: &[i64],
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM bots.askers WHERE bot_id = $1 AND NOT account = ANY($2)")
        .bind(id)
        .bind(accounts)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO bots.askers (bot_id, account) SELECT $1, unnest($2::bigint[]) \
         ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(accounts)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE bots.bots SET revision = revision + 1, changed_at = $2 WHERE id = $1")
        .bind(id)
        .bind(now)
        .execute(conn)
        .await?;
    Ok(())
}

/// Keeps the confirmation of the terms of the revision that it names (THR-273).
pub(super) async fn set_terms(
    conn: &mut PgConnection,
    id: BotId,
    terms: &Terms,
) -> Result<(), Error> {
    let (device, folder, any_device) = terms.place.parts();
    sqlx::query(
        "UPDATE bots.bots SET terms_at = $2, terms_revision = $3, terms_program = $4, \
         terms_device_id = $5, terms_folder = $6, terms_any_device = $7, \
         revision = revision + 1, changed_at = $2 WHERE id = $1",
    )
    .bind(id)
    .bind(terms.at)
    .bind(terms.revision)
    .bind(terms.program.as_str())
    .bind(device)
    .bind(folder)
    .bind(any_device)
    .execute(conn)
    .await?;
    Ok(())
}

/// Deletes the record of a bot with its askers and triggers.
pub(super) async fn delete(conn: &mut PgConnection, id: BotId) -> Result<(), Error> {
    sqlx::query("DELETE FROM bots.bots WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}
