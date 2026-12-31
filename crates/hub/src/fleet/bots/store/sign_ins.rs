//! The SQL of `bots.agent_account_values`: the sealed values of the accounts (THR-264, THR-341), and
//! the read of `bots.hub_sign_ins`, where a hub of before the accounts kept them. A read for a list
//! gives no value; [`sealed`] alone reads one, for the runner.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};

use super::super::{
    Error,
    accounts::{Held, Kind},
    model::Program,
    sign_ins::CopiedSignIn,
};
use crate::{
    fleet::credentials::Sealed,
    ids::{AgentAccountId, DeviceId},
};

/// The account that a run on the hub uses: the named one, or the default of the program. It must be
/// of the program, hold a value and not need a new sign-in; `$1` is the program and `$2` the account.
/// `$3` also takes one that the vendor refused, for a test.
const USABLE: &str = "FROM bots.agent_accounts AS account JOIN bots.agent_account_values AS value \
    ON value.account_id = account.id WHERE account.program = $1 \
    AND (account.state <> 'needs_sign_in' OR ($3 AND account.failure = 'refused')) \
    AND (account.id = $2 OR ($2::uuid IS NULL AND account.is_default))";

/// What a value is opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::bots) enum Purpose {
    Run,
    /// A test of the account (THR-347), also of one that the vendor refused.
    Check,
}

/// A value as the store holds it, with its account.
pub(in crate::fleet::bots) struct Stored {
    pub held: Held,
    pub kind: Kind,
    pub copy: u64,
    pub sealed: Sealed,
}

/// The key ID, the nonce and the ciphertext of a sealed value.
type Parts = (String, Vec<u8>, Vec<u8>);
type Row = (AgentAccountId, String, Option<DeviceId>, DateTime<Utc>, i64);
/// A [`Row`] whose value is gone, and whether its account started to need a sign-in by that.
type GoneRow = (
    AgentAccountId,
    String,
    Option<DeviceId>,
    DateTime<Utc>,
    i64,
    bool,
);

fn copied((account, program, device, copied_at, copy): Row) -> Result<CopiedSignIn, Error> {
    Ok(CopiedSignIn {
        account,
        program: Program::parse(&program).ok_or(Error::Unreadable)?,
        device,
        copied_at,
        copy: revision(copy)?,
    })
}

fn revision(copy: i64) -> Result<u64, Error> {
    u64::try_from(copy).map_err(|_| Error::Unreadable)
}

/// A revision as the column holds it; one above the column's range matches no row.
fn stored(copy: u64) -> i64 {
    i64::try_from(copy).unwrap_or(i64::MAX)
}

fn unsealed((key_id, nonce, ciphertext): Parts) -> Result<Sealed, Error> {
    Sealed::from_parts(&nonce, ciphertext, key_id).map_err(|_| Error::Unreadable)
}

/// The sign-in of each default account that holds one, by program; no value and no API key.
pub(in crate::fleet::bots) async fn defaults(
    conn: impl PgExecutor<'_>,
) -> Result<Vec<CopiedSignIn>, Error> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT account.id, account.program, account.device_id, account.signed_in_at, value.copy \
         FROM bots.agent_accounts AS account JOIN bots.agent_account_values AS value \
         ON value.account_id = account.id WHERE account.is_default AND account.kind <> 'api_key' \
         AND account.program = ANY($1) ORDER BY account.program",
    )
    .bind(Program::ALL.map(Program::as_str).as_slice())
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(copied).collect()
}

/// Keeps the sealed value of `account` in place of its earlier one, with the next revision of the
/// sequence, which never repeats (K12 Section 8.1). Returns the revision.
pub(in crate::fleet::bots) async fn keep(
    conn: &mut PgConnection,
    account: AgentAccountId,
    sealed: &Sealed,
) -> Result<u64, Error> {
    let copy: i64 = sqlx::query_scalar(
        "INSERT INTO bots.agent_account_values (account_id, key_id, nonce, ciphertext) \
         VALUES ($1, $2, $3, $4) ON CONFLICT (account_id) DO UPDATE SET \
         key_id = $2, nonce = $3, ciphertext = $4, copy = nextval('bots.hub_sign_in_copies') \
         RETURNING copy",
    )
    .bind(account)
    .bind(sealed.key_id())
    .bind(sealed.nonce())
    .bind(sealed.ciphertext())
    .fetch_one(conn)
    .await?;
    revision(copy)
}

/// The revision of the value of `account`, locked until the end of the transaction, so two refreshes
/// of one revision cannot both pass (K12 Section 8.2). `None` when it holds none.
pub(in crate::fleet::bots) async fn current(
    conn: &mut PgConnection,
    account: AgentAccountId,
) -> Result<Option<u64>, Error> {
    let copy: Option<i64> = sqlx::query_scalar(
        "SELECT copy FROM bots.agent_account_values WHERE account_id = $1 FOR UPDATE",
    )
    .bind(account)
    .fetch_optional(conn)
    .await?;
    copy.map(revision).transpose()
}

/// Replaces the value of `account` at revision `copy` and gives it the next revision. Returns the new
/// revision; `None` when the row is no longer at `copy`.
pub(in crate::fleet::bots) async fn refresh(
    conn: &mut PgConnection,
    (account, copy): (AgentAccountId, u64),
    sealed: &Sealed,
) -> Result<Option<u64>, Error> {
    let next: Option<i64> = sqlx::query_scalar(
        "UPDATE bots.agent_account_values SET key_id = $3, nonce = $4, ciphertext = $5, \
         copy = nextval('bots.hub_sign_in_copies') \
         WHERE account_id = $1 AND copy = $2 RETURNING copy",
    )
    .bind(account)
    .bind(stored(copy))
    .bind(sealed.key_id())
    .bind(sealed.nonce())
    .bind(sealed.ciphertext())
    .fetch_optional(conn)
    .await?;
    next.map(revision).transpose()
}

/// Deletes the value of each account that is a copy from `device`, of `program` only when it is set.
/// The accounts stay, and need a new sign-in (THR-348). Returns the deleted copies, each
/// with whether its account started to need a sign-in by that.
pub(in crate::fleet::bots) async fn forget_device(
    conn: &mut PgConnection,
    (device, program): (DeviceId, Option<Program>),
) -> Result<Vec<(CopiedSignIn, bool)>, Error> {
    let programs: Vec<&str> = Program::ALL
        .into_iter()
        .filter(|known| program.is_none_or(|program| program == *known))
        .map(Program::as_str)
        .collect();
    for lock_or_delete in [
        // The account first and its value second, as each other change of an account.
        "SELECT 1 FROM bots.agent_accounts WHERE device_id = $1 AND program = ANY($2) \
         ORDER BY id FOR UPDATE",
        // A copy of before the accounts that did not open stays there (THR-343).
        "DELETE FROM bots.hub_sign_ins WHERE device_id = $1 AND program = ANY($2)",
    ] {
        sqlx::query(lock_or_delete)
            .bind(device)
            .bind(&programs)
            .execute(&mut *conn)
            .await?;
    }
    let rows: Vec<GoneRow> = sqlx::query_as(
        "WITH gone AS (DELETE FROM bots.agent_account_values AS value \
         USING bots.agent_accounts AS account \
         WHERE account.id = value.account_id AND account.device_id = $1 \
         AND account.program = ANY($2) RETURNING value.account_id, value.copy, \
         account.state <> 'needs_sign_in' AS started) \
         UPDATE bots.agent_accounts AS account \
         SET state = 'needs_sign_in', failure = 'computer_signed_out' \
         FROM gone WHERE account.id = gone.account_id \
         RETURNING account.id, account.program, account.device_id, account.signed_in_at, gone.copy, \
         gone.started",
    )
    .bind(device)
    .bind(&programs)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|(id, program, device, at, copy, started)| {
            Ok((copied((id, program, device, at, copy))?, started))
        })
        .collect()
}

/// The account that a run of `program` on the hub uses, and the computer of its copy; `None` when no
/// run can start.
pub(in crate::fleet::bots) async fn usable(
    conn: impl PgExecutor<'_>,
    (program, account): (Program, Option<AgentAccountId>),
) -> Result<Option<(AgentAccountId, Option<DeviceId>)>, Error> {
    let sql = format!("SELECT account.id, account.device_id {USABLE}");
    Ok(sqlx::query_as(&sql)
        .bind(program.as_str())
        .bind(account)
        .bind(false)
        .fetch_optional(conn)
        .await?)
}

/// The account that a run or a test of `program` on the hub uses, with its value.
pub(in crate::fleet::bots) async fn sealed(
    conn: impl PgExecutor<'_>,
    (program, account): (Program, Option<AgentAccountId>),
    purpose: Purpose,
) -> Result<Option<Stored>, Error> {
    #[derive(sqlx::FromRow)]
    struct Row {
        id: AgentAccountId,
        signed_in_at: DateTime<Utc>,
        kind: String,
        copy: i64,
        key_id: String,
        nonce: Vec<u8>,
        ciphertext: Vec<u8>,
    }
    let sql = format!(
        "SELECT account.id, account.signed_in_at, account.kind, value.copy, value.key_id, \
         value.nonce, value.ciphertext {USABLE}"
    );
    let row: Option<Row> = sqlx::query_as(&sql)
        .bind(program.as_str())
        .bind(account)
        .bind(purpose == Purpose::Check)
        .fetch_optional(conn)
        .await?;
    row.map(|row| {
        Ok(Stored {
            held: Held {
                account: row.id,
                signed_in_at: row.signed_in_at,
            },
            kind: Kind::parse(&row.kind).ok_or(Error::Unreadable)?,
            copy: revision(row.copy)?,
            sealed: unsealed((row.key_id, row.nonce, row.ciphertext))?,
        })
    })
    .transpose()
}

/// A sign-in that a hub of before the accounts kept.
pub(in crate::fleet::bots) struct Earlier {
    pub program: Program,
    pub device: Option<DeviceId>,
    pub copied_at: DateTime<Utc>,
    pub sealed: Sealed,
}

/// Each sign-in of before the accounts, locked until the end of the transaction.
pub(in crate::fleet::bots) async fn earlier(
    conn: &mut PgConnection,
) -> Result<Vec<Earlier>, Error> {
    type EarlierRow = (
        String,
        Option<DeviceId>,
        DateTime<Utc>,
        String,
        Vec<u8>,
        Vec<u8>,
    );
    let rows: Vec<EarlierRow> = sqlx::query_as(
        "SELECT program, device_id, copied_at, key_id, nonce, ciphertext FROM bots.hub_sign_ins \
         ORDER BY program FOR UPDATE",
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|(program, device, copied_at, key_id, nonce, ciphertext)| {
            Ok(Earlier {
                program: Program::parse(&program).ok_or(Error::Unreadable)?,
                device,
                copied_at,
                sealed: unsealed((key_id, nonce, ciphertext))?,
            })
        })
        .collect()
}

/// Deletes the sign-in of `program` of before the accounts.
pub(in crate::fleet::bots) async fn drop_earlier(
    conn: &mut PgConnection,
    program: Program,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM bots.hub_sign_ins WHERE program = $1")
        .bind(program.as_str())
        .execute(conn)
        .await?;
    Ok(())
}
