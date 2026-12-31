//! The wrong codes of an operator for decisions that ask for a new code (HOST-076). The caller
//! holds the row of the operator.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use crate::ids::OperatorId;

/// Whether no code of the operator is taken at `now`.
pub(in crate::fleet::access) async fn new_codes_closed(
    conn: &mut PgConnection,
    operator: OperatorId,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "select coalesce(new_codes_closed_until > $2, false) from access.operators where id = $1",
    )
    .bind(operator)
    .bind(now)
    .fetch_one(conn)
    .await
}

/// Counts one wrong code. The last of `most` takes no code until `until`, starts the count again
/// and gives true.
pub(in crate::fleet::access) async fn fail_new_code(
    conn: &mut PgConnection,
    operator: OperatorId,
    (most, until): (i16, DateTime<Utc>),
) -> Result<bool, sqlx::Error> {
    let failures: i16 = sqlx::query_scalar(
        "update access.operators set new_code_failures = new_code_failures + 1 where id = $1
         returning new_code_failures",
    )
    .bind(operator)
    .fetch_one(&mut *conn)
    .await?;
    if failures < most {
        return Ok(false);
    }
    sqlx::query(
        "update access.operators set new_code_failures = 0, new_codes_closed_until = $2
         where id = $1",
    )
    .bind(operator)
    .bind(until)
    .execute(conn)
    .await?;
    Ok(true)
}

/// A right code starts the count again.
pub(in crate::fleet::access) async fn pass_new_code(
    conn: &mut PgConnection,
    operator: OperatorId,
) -> Result<(), sqlx::Error> {
    sqlx::query("update access.operators set new_code_failures = 0 where id = $1")
        .bind(operator)
        .execute(conn)
        .await
        .map(drop)
}
