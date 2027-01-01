//! The SQL of `bots.agent_accounts`: what a read of an account may give (THR-341). The sealed values
//! are in [`super::sign_ins`]; no function here reads one.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgExecutor};
use uuid::Uuid;

use super::super::{
    Error,
    accounts::{Account, Failure, Held, Kind, State},
    model::Program,
};
use crate::ids::{AgentAccountId, DeviceId};

/// The columns of an account, for a query that names the table `account`. An account with no value
/// needs a new sign-in, also when its row says something else: a backup holds no value (THR-264).
const COLUMNS: &str = "account.id, account.program, account.label, account.kind, account.device_id, \
    account.is_default, account.state, account.failure, account.last_worked_at, \
    account.last_failed_at, account.added_at, account.signed_in_at, \
    EXISTS (SELECT 1 FROM bots.agent_account_values AS value WHERE value.account_id = account.id) \
    AS has_value";

#[derive(FromRow)]
struct Row {
    id: AgentAccountId,
    program: String,
    label: String,
    kind: String,
    device_id: Option<DeviceId>,
    is_default: bool,
    state: String,
    failure: Option<String>,
    last_worked_at: Option<DateTime<Utc>>,
    last_failed_at: Option<DateTime<Utc>>,
    added_at: DateTime<Utc>,
    signed_in_at: DateTime<Utc>,
    has_value: bool,
}

impl Row {
    /// The account; `None` for a program that this hub does not know: a newer hub made it.
    fn account(self) -> Result<Option<Account>, Error> {
        let Some(program) = Program::parse(&self.program) else {
            return Ok(None);
        };
        let failure = self.failure.as_deref().map(Failure::parse);
        let state = match (self.state.as_str(), failure) {
            ("needs_sign_in", Some(Some(failure))) => State::NeedsSignIn(failure),
            ("not_used" | "working", None) if !self.has_value => {
                State::NeedsSignIn(Failure::ValueMissing)
            }
            ("not_used", None) => State::NotUsed,
            ("working", None) => State::Working,
            _ => return Err(Error::Unreadable),
        };
        Ok(Some(Account {
            id: self.id,
            program,
            label: self.label,
            kind: Kind::parse(&self.kind).ok_or(Error::Unreadable)?,
            device: self.device_id,
            is_default: self.is_default,
            state,
            last_worked_at: self.last_worked_at,
            last_failed_at: self.last_failed_at,
            added_at: self.added_at,
            signed_in_at: self.signed_in_at,
        }))
    }
}

/// Lets one transaction at a time change the accounts of `program`: the label and the default are
/// each unique for a program.
pub(in crate::fleet::bots) async fn lock(
    conn: &mut PgConnection,
    program: Program,
) -> Result<(), Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 1113))")
        .bind(program.as_str())
        .execute(conn)
        .await?;
    Ok(())
}

/// Locks the rows of the accounts of `program` until the transaction ends, by ID, as
/// [`super::sign_ins::forget_device`] does. Each change locks the account first and its value second.
pub(in crate::fleet::bots) async fn hold(
    conn: &mut PgConnection,
    program: Program,
) -> Result<(), Error> {
    sqlx::query("SELECT 1 FROM bots.agent_accounts WHERE program = $1 ORDER BY id FOR UPDATE")
        .bind(program.as_str())
        .execute(conn)
        .await?;
    Ok(())
}

/// Each account, of `program` only when it is set: by program, the default first, then by label.
pub(in crate::fleet::bots) async fn list(
    conn: impl PgExecutor<'_>,
    program: Option<Program>,
) -> Result<Vec<Account>, Error> {
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM bots.agent_accounts AS account \
         WHERE $1::text IS NULL OR account.program = $1 \
         ORDER BY account.program, account.is_default DESC, account.label"
    ))
    .bind(program.map(Program::as_str))
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .filter_map(|row| row.account().transpose())
        .collect()
}

/// One account; `None` when none has this ID.
pub(in crate::fleet::bots) async fn get(
    conn: impl PgExecutor<'_>,
    id: AgentAccountId,
) -> Result<Option<Account>, Error> {
    let row: Option<Row> = sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM bots.agent_accounts AS account WHERE account.id = $1"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await?;
    row.map(Row::account)
        .transpose()
        .map(Option::unwrap_or_default)
}

/// Adds an account that no run used.
pub(in crate::fleet::bots) async fn add(
    conn: &mut PgConnection,
    account: &Account,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO bots.agent_accounts \
         (id, program, label, kind, device_id, is_default, added_at, signed_in_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(account.id)
    .bind(account.program.as_str())
    .bind(&account.label)
    .bind(account.kind.as_str())
    .bind(account.device)
    .bind(account.is_default)
    .bind(account.added_at)
    .bind(account.signed_in_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// Marks an account that got a new value from the person: no run used that value (THR-348). Returns
/// whether the account was there.
pub(in crate::fleet::bots) async fn renew(
    conn: &mut PgConnection,
    id: AgentAccountId,
    (kind, device): (Kind, Option<DeviceId>),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let done = sqlx::query(
        "UPDATE bots.agent_accounts SET kind = $2, device_id = $3, state = 'not_used', \
         failure = NULL, signed_in_at = $4 WHERE id = $1",
    )
    .bind(id)
    .bind(kind.as_str())
    .bind(device)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Marks the account of a run that worked. A computer that signed out took its value, so a run that
/// started before does not bring it back.
pub(in crate::fleet::bots) async fn worked(
    conn: &mut PgConnection,
    held: Held,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE bots.agent_accounts SET state = 'working', failure = NULL, last_worked_at = $3 \
         WHERE id = $1 AND signed_in_at = $2 AND (failure IS NULL OR failure = 'refused')",
    )
    .bind(held.account)
    .bind(held.signed_in_at)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Marks the account of a run that the vendor refused. Returns whether it started to need a sign-in:
/// false when it did before, and for a sign-in that is not the one of the run.
pub(in crate::fleet::bots) async fn refused(
    conn: &mut PgConnection,
    held: Held,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let started: Option<bool> = sqlx::query_scalar(
        "WITH before AS (SELECT id, state FROM bots.agent_accounts \
             WHERE id = $1 AND signed_in_at = $2 AND (failure IS NULL OR failure = 'refused') \
             FOR UPDATE), \
         marked AS (UPDATE bots.agent_accounts AS account SET state = 'needs_sign_in', \
             failure = 'refused', last_failed_at = $3 FROM before WHERE account.id = before.id) \
         SELECT state <> 'needs_sign_in' FROM before",
    )
    .bind(held.account)
    .bind(held.signed_in_at)
    .bind(now)
    .fetch_optional(conn)
    .await?;
    Ok(started.unwrap_or(false))
}

/// Records that a test starts at `now`; false when the last one started after `since`.
pub(in crate::fleet::bots) async fn tested(
    conn: &mut PgConnection,
    id: AgentAccountId,
    (now, since): (DateTime<Utc>, DateTime<Utc>),
) -> Result<bool, Error> {
    let done = sqlx::query(
        "UPDATE bots.agent_accounts SET tested_at = $2 \
         WHERE id = $1 AND (tested_at IS NULL OR tested_at <= $3)",
    )
    .bind(id)
    .bind(now)
    .bind(since)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

pub(in crate::fleet::bots) async fn rename(
    conn: &mut PgConnection,
    id: AgentAccountId,
    label: &str,
) -> Result<(), Error> {
    sqlx::query("UPDATE bots.agent_accounts SET label = $2 WHERE id = $1")
        .bind(id)
        .bind(label)
        .execute(conn)
        .await?;
    Ok(())
}

/// Makes `id` the one default account of `program`. The old default goes first: the index permits
/// one at each moment.
pub(in crate::fleet::bots) async fn set_default(
    conn: &mut PgConnection,
    (program, id): (Program, AgentAccountId),
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE bots.agent_accounts SET is_default = false WHERE program = $1 AND is_default",
    )
    .bind(program.as_str())
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE bots.agent_accounts SET is_default = true WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Deletes an account, and its value with it.
pub(in crate::fleet::bots) async fn delete(
    conn: &mut PgConnection,
    id: AgentAccountId,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM bots.agent_accounts WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The names of the bots that use an account when they run on the hub, with that account: the one
/// that a bot names, or the default of its program.
pub(in crate::fleet::bots) async fn users(
    conn: impl PgExecutor<'_>,
) -> Result<Vec<(AgentAccountId, String)>, Error> {
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT account.id, bot.name FROM bots.bots AS bot JOIN bots.agent_accounts AS account \
         ON account.program = bot.program AND (account.id = bot.account_id \
         OR (bot.account_id IS NULL AND account.is_default)) \
         WHERE bot.device_id IS NULL ORDER BY bot.name",
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name)| (id.into(), name))
        .collect())
}
