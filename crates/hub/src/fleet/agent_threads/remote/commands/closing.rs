//! Closes what waits for a thread that ends: its commands and its control offer.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::fleet::agent_threads::remote::{Error, Owner};

pub(super) async fn cancel_prompts(
    conn: &mut PgConnection,
    owner: Owner,
    launch: Uuid,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE agent_threads.remote_commands SET state = 'refused', cause = 'cancelled_by_stop', payload = NULL, closed_at = clock_timestamp()
         WHERE account_id = $1 AND launch_id = $2 AND kind = 'prompt' AND state = 'waiting'",
    )
    .bind(owner.account)
    .bind(launch)
    .execute(conn)
    .await?;
    Ok(())
}

/// The end of the tree stays: the threads below can work on when their parent ended (WKS-058).
pub(super) async fn close_control(
    conn: &mut PgConnection,
    owner: Owner,
    launch: Uuid,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE agent_threads.launches SET control_closed = true WHERE account_id = $1 AND launch_id = $2",
    )
    .bind(owner.account)
    .bind(launch)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE agent_threads.control_offers SET offer = NULL
         WHERE account_id = $1 AND launch_id = $2",
    )
    .bind(owner.account)
    .bind(launch)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE agent_threads.remote_commands SET state = 'refused', cause = 'thread_ended', payload = NULL, closed_at = clock_timestamp()
         WHERE account_id = $1 AND launch_id = $2
           AND (state = 'waiting' OR (state = 'delivered' AND kind = 'stop'))
           AND payload->>'kind' IS DISTINCT FROM 'stop_tree'",
    )
    .bind(owner.account)
    .bind(launch)
    .execute(conn)
    .await?;
    Ok(())
}
