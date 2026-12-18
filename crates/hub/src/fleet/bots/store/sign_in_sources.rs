//! The only SQL of `bots.sign_in_reports` and `bots.sign_in_sources`: the sign-in state that each
//! node reports for its programs (K8 Section 14.2, TH205). No column holds an account, a path or a
//! token.

use chrono::{DateTime, Utc};
use daemon_core::wire::{SignInCopySwitch, SignInState};
use sqlx::{PgConnection, PgExecutor};

use super::super::{Error, model::Program, sign_ins::sources::SignInSource};
use crate::ids::DeviceId;

type Row = (DeviceId, String, String, String, DateTime<Utc>);

/// Keeps `revision` as the report of `device` when it is strictly greater than the stored one,
/// and then replaces the rows with `rows`. Returns whether it replaced them, and the revision
/// that the hub holds now.
pub(in crate::fleet::bots) async fn report(
    conn: &mut PgConnection,
    (device, revision): (DeviceId, i64),
    rows: &[(Program, SignInState, SignInCopySwitch)],
    now: DateTime<Utc>,
) -> Result<(bool, i64), Error> {
    let newer: Option<i64> = sqlx::query_scalar(
        "INSERT INTO bots.sign_in_reports (device_id, revision, reported_at) VALUES ($1, $2, $3) \
         ON CONFLICT (device_id) DO UPDATE SET revision = $2, reported_at = $3 \
         WHERE bots.sign_in_reports.revision < $2 RETURNING revision",
    )
    .bind(device)
    .bind(revision)
    .bind(now)
    .fetch_optional(&mut *conn)
    .await?;
    if newer.is_none() {
        let held: i64 =
            sqlx::query_scalar("SELECT revision FROM bots.sign_in_reports WHERE device_id = $1")
                .bind(device)
                .fetch_one(&mut *conn)
                .await?;
        return Ok((false, held));
    }
    sqlx::query("DELETE FROM bots.sign_in_sources WHERE device_id = $1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    for (program, state, copy) in rows {
        sqlx::query(
            "INSERT INTO bots.sign_in_sources (device_id, program, state, copy) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(device)
        .bind(program.as_str())
        .bind(state_word(*state))
        .bind(copy_word(*copy))
        .execute(&mut *conn)
        .await?;
    }
    // A subsequent sign-in or switch change must not revive an older grant.
    sqlx::query(
        "WITH withdrawn AS (
           UPDATE agent_threads.native_provider_leases n SET revoked=true
           WHERE n.source=$1 AND NOT n.revoked AND NOT EXISTS (
             SELECT FROM bots.sign_in_sources s WHERE s.device_id=n.source AND s.program=n.program
               AND s.state='signed_in' AND s.copy='permitted')
         )
         UPDATE agent_threads.provider_grants g SET revoked=true
         WHERE g.source=$1 AND NOT g.revoked AND NOT EXISTS (
           SELECT FROM bots.sign_in_sources s WHERE s.device_id=g.source AND s.program=g.program
             AND s.state='signed_in' AND s.copy='permitted')",
    )
    .bind(device)
    .execute(conn)
    .await?;
    Ok((true, revision))
}

/// Each reported program, by node and program; of `program` only when it is set.
pub(in crate::fleet::bots) async fn sources(
    conn: impl PgExecutor<'_>,
    program: Option<Program>,
) -> Result<Vec<SignInSource>, Error> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT s.device_id, s.program, s.state, s.copy, r.reported_at \
         FROM bots.sign_in_sources s JOIN bots.sign_in_reports r USING (device_id) \
         WHERE ($1::text IS NULL OR s.program = $1) ORDER BY s.device_id, s.program",
    )
    .bind(program.map(Program::as_str))
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(source).collect()
}

fn source((device, program, state, copy, reported_at): Row) -> Result<SignInSource, Error> {
    Ok(SignInSource {
        device,
        program: Program::parse(&program).ok_or(Error::Unreadable)?,
        state: match state.as_str() {
            "signed_in" => SignInState::SignedIn,
            "signed_out" => SignInState::SignedOut,
            "unknown" => SignInState::Unknown,
            _ => return Err(Error::Unreadable),
        },
        copy: match copy.as_str() {
            "permitted" => SignInCopySwitch::Permitted,
            "off" => SignInCopySwitch::Off,
            "unsupported" => SignInCopySwitch::Unsupported,
            _ => return Err(Error::Unreadable),
        },
        reported_at,
    })
}

const fn state_word(state: SignInState) -> &'static str {
    match state {
        SignInState::SignedIn => "signed_in",
        SignInState::SignedOut => "signed_out",
        SignInState::Unknown => "unknown",
    }
}

const fn copy_word(copy: SignInCopySwitch) -> &'static str {
    match copy {
        SignInCopySwitch::Permitted => "permitted",
        SignInCopySwitch::Off => "off",
        SignInCopySwitch::Unsupported => "unsupported",
    }
}
