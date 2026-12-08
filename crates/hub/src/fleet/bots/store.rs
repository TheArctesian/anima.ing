//! The only SQL of the tables of the schema `bots` (K2, range 1100-1119).

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use super::model::{
    Asker, Bot, Definition, EventKind, Place, Program, Schedule, Terms, Trigger, TriggerOutcome,
    Weekday, When,
};
use super::{Error, TriggerQuery};
use crate::ids::{BotId, DeviceId};

const COLUMNS: &str = "id, name, program, project_id, repository_id, device_id, folder, \
    instructions, schedule_time, schedule_days, schedule_every_hours, schedule_time_zone, events, \
    workers, paused, skipped_while_paused, active_run, terms_at, terms_revision, terms_program, \
    terms_device_id, terms_folder, revision, created_at, changed_at";

#[derive(FromRow)]
struct Row {
    id: BotId,
    name: String,
    program: String,
    project_id: Uuid,
    repository_id: Uuid,
    device_id: Option<DeviceId>,
    folder: Option<String>,
    instructions: String,
    schedule_time: Option<String>,
    schedule_days: Option<Vec<String>>,
    schedule_every_hours: Option<i32>,
    schedule_time_zone: Option<String>,
    events: Vec<String>,
    workers: i32,
    paused: bool,
    skipped_while_paused: i32,
    active_run: Option<Uuid>,
    terms_at: Option<DateTime<Utc>>,
    terms_revision: Option<i32>,
    terms_program: Option<String>,
    terms_device_id: Option<DeviceId>,
    terms_folder: Option<String>,
    revision: i32,
    created_at: DateTime<Utc>,
    changed_at: DateTime<Utc>,
}

fn place(device: Option<DeviceId>, folder: Option<String>) -> Result<Place, Error> {
    match (device, folder) {
        (None, None) => Ok(Place::Hub),
        (Some(device), Some(folder)) => Ok(Place::Node { device, folder }),
        _ => Err(Error::Unreadable),
    }
}

fn schedule(row: &Row) -> Result<Option<Schedule>, Error> {
    let Some(time_zone) = row.schedule_time_zone.clone() else {
        return Ok(None);
    };
    let when = match (
        &row.schedule_time,
        &row.schedule_days,
        row.schedule_every_hours,
    ) {
        (Some(time), Some(days), None) => When::At {
            time: time.clone(),
            days: days
                .iter()
                .map(|day| Weekday::parse(day).ok_or(Error::Unreadable))
                .collect::<Result<_, _>>()?,
        },
        (None, None, Some(hours)) => When::Every { hours },
        _ => return Err(Error::Unreadable),
    };
    Ok(Some(Schedule { when, time_zone }))
}

fn terms(row: &Row) -> Result<Option<Terms>, Error> {
    let (Some(at), Some(revision), Some(program)) = (
        row.terms_at,
        row.terms_revision,
        row.terms_program.as_deref(),
    ) else {
        return Ok(None);
    };
    Ok(Some(Terms {
        at,
        revision,
        program: Program::parse(program).ok_or(Error::Unreadable)?,
        place: place(row.terms_device_id, row.terms_folder.clone())?,
    }))
}

impl Row {
    fn into_bot(self, askers: Vec<Asker>) -> Result<Bot, Error> {
        let schedule = schedule(&self)?;
        let terms = terms(&self)?;
        let events = (self.events.iter())
            .map(|event| EventKind::parse(event).ok_or(Error::Unreadable))
            .collect::<Result<_, _>>()?;
        Ok(Bot {
            id: self.id,
            definition: Definition {
                name: self.name,
                program: Program::parse(&self.program).ok_or(Error::Unreadable)?,
                project: self.project_id.into(),
                repository: self.repository_id.into(),
                place: place(self.device_id, self.folder)?,
                instructions: self.instructions,
                schedule,
                events,
                workers: self.workers,
            },
            askers,
            paused: self.paused,
            skipped_while_paused: self.skipped_while_paused,
            active_run: self.active_run,
            terms,
            revision: self.revision,
            created_at: self.created_at,
            changed_at: self.changed_at,
        })
    }
}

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
    let (device, folder) = definition.place.parts();
    let (time, days, hours, zone) = schedule_columns(definition.schedule.as_ref());
    let events: Vec<&str> = definition.events.iter().map(|e| e.as_str()).collect();
    let statement = if new {
        "INSERT INTO bots.bots (id, name, program, project_id, repository_id, device_id, folder, \
         instructions, schedule_time, schedule_days, schedule_every_hours, schedule_time_zone, \
         events, workers, revision, created_at, changed_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, 1, $15, $15)"
    } else {
        "UPDATE bots.bots SET name = $2, program = $3, project_id = $4, repository_id = $5, \
         device_id = $6, folder = $7, instructions = $8, schedule_time = $9, schedule_days = $10, \
         schedule_every_hours = $11, schedule_time_zone = $12, events = $13, workers = $14, \
         terms_at = NULL, terms_revision = NULL, terms_program = NULL, terms_device_id = NULL, \
         terms_folder = NULL, revision = revision + 1, changed_at = $15 WHERE id = $1"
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
        .execute(conn)
        .await;
    match written {
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => Err(Error::NameTaken),
        other => other.map(drop).map_err(Error::from),
    }
}

/// Pauses or resumes; a resume sets the count of skipped triggers to 0 (THR-279).
pub(super) async fn set_paused(
    conn: &mut PgConnection,
    id: BotId,
    paused: bool,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE bots.bots SET paused = $2, \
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
    let (device, folder) = terms.place.parts();
    sqlx::query(
        "UPDATE bots.bots SET terms_at = $2, terms_revision = $3, terms_program = $4, \
         terms_device_id = $5, terms_folder = $6, revision = revision + 1, changed_at = $2 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(terms.at)
    .bind(terms.revision)
    .bind(terms.program.as_str())
    .bind(device)
    .bind(folder)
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

#[derive(FromRow)]
struct TriggerRow {
    id: Uuid,
    bot_id: BotId,
    kind: String,
    reference: String,
    repository_id: Option<Uuid>,
    author: Option<i64>,
    author_login: Option<String>,
    at: DateTime<Utc>,
    outcome: String,
    reason: Option<String>,
    thread: Option<Uuid>,
}

impl TriggerRow {
    fn into_trigger(self) -> Result<Trigger, Error> {
        use super::model::{Reason, TriggerKind};
        Ok(Trigger {
            id: self.id.into(),
            bot: self.bot_id,
            kind: TriggerKind::parse(&self.kind).ok_or(Error::Unreadable)?,
            reference: self.reference,
            repository: self.repository_id.map(Into::into),
            author: self.author,
            author_login: self.author_login,
            at: self.at,
            outcome: TriggerOutcome::parse(&self.outcome).ok_or(Error::Unreadable)?,
            reason: (self.reason.as_deref())
                .map(|reason| Reason::parse(reason).ok_or(Error::Unreadable))
                .transpose()?,
            thread: self.thread,
        })
    }
}

/// One page of the triggers of a bot, newest first, with one row more than `first` when a page
/// follows.
pub(super) async fn triggers(db: &PgPool, query: &TriggerQuery) -> Result<Vec<Trigger>, Error> {
    let (after_at, after_id) = query.after.unzip();
    let rows: Vec<TriggerRow> = sqlx::query_as(
        "SELECT id, bot_id, kind, reference, repository_id, author, author_login, at, outcome, \
         reason, thread FROM bots.triggers \
         WHERE bot_id = $1 AND ($2::text IS NULL OR outcome = $2) \
           AND ($3::timestamptz IS NULL OR (at, id) < ($3, $4)) \
         ORDER BY at DESC, id DESC LIMIT $5",
    )
    .bind(query.bot)
    .bind(query.outcome.map(TriggerOutcome::as_str))
    .bind(after_at)
    .bind(after_id)
    .bind(i64::from(query.first) + 1)
    .fetch_all(db)
    .await?;
    rows.into_iter().map(TriggerRow::into_trigger).collect()
}
