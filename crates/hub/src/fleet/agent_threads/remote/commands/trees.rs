//! The end of a thread with each thread that its agent started (WKS-058), for a computer whose Anima.ing can do
//! that. The hub asks for it once for each launch, and it stays asked until the computer answers. It does not
//! depend on the thread of the launch: that one can end first, and the threads below it work on.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{KEY, Payload, insert};
use crate::fleet::agent_threads::{
    remote::{Error, Owner, store},
    store::turns,
};

/// Whether the Anima.ing of the device ends a thread with each thread below it, by its last claim.
pub(super) async fn can(conn: &mut PgConnection, owner: Owner) -> Result<bool, Error> {
    let can: Option<bool> = sqlx::query_scalar(
        "SELECT tree_stops FROM agent_threads.start_offers WHERE device_id = $1 AND account_id = $2",
    )
    .bind(owner.device)
    .bind(owner.account)
    .fetch_optional(conn)
    .await?;
    Ok(can.unwrap_or(false))
}

/// Whether the computer spoke to the hub a short time ago, so that it asks for its commands now.
pub(super) async fn on(
    conn: &mut PgConnection,
    owner: Owner,
    at: DateTime<Utc>,
) -> Result<bool, Error> {
    let on = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM agent_threads.start_offers \
                        WHERE device_id = $1 AND account_id = $2 AND expires_at > $3)",
    )
    .bind(owner.device)
    .bind(owner.account)
    .bind(at)
    .fetch_one(conn)
    .await?;
    Ok(on)
}

/// Keeps the end of the tree for each of `launches` whose thread can still work, and for each whose thread
/// ended and left a thread below it that works.
pub(super) async fn ask(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    launches: &[Uuid],
) -> Result<(), Error> {
    if !can(conn, owner).await? {
        return Ok(());
    }
    let left = left_at_work(conn, owner, launches).await?;
    sqlx::query(
        "UPDATE agent_threads.launches \
         SET tree_stop_asked_at = $4, stop_asked_at = coalesce(stop_asked_at, $4) \
         WHERE account_id = $1 AND device_id = $2 AND launch_id = ANY($3) \
           AND tree_stop_asked_at IS NULL AND NOT tree_stop_refused AND NOT withdrawn \
           AND (evidence IS NULL OR evidence = 'created') \
           AND (launch_id = ANY($5) OR (NOT control_closed AND NOT EXISTS ( \
               SELECT FROM agent_threads.summaries AS summary \
               WHERE summary.id = launches.thread_id AND summary.state = 'stopped')))",
    )
    .bind(owner.account)
    .bind(owner.device)
    .bind(launches)
    .bind(at)
    .bind(left)
    .execute(conn)
    .await?;
    Ok(())
}

/// Those of `launches` with a thread below theirs that works.
async fn left_at_work(
    conn: &mut PgConnection,
    owner: Owner,
    launches: &[Uuid],
) -> Result<Vec<Uuid>, Error> {
    let roots: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT launch.launch_id, summary.id FROM agent_threads.launches AS launch \
         JOIN agent_threads.summaries AS summary \
           ON summary.device_id = launch.device_id AND summary.runner_id = launch.runner_id \
         WHERE launch.account_id = $1 AND launch.device_id = $2 AND launch.launch_id = ANY($3) \
           AND launch.\"authorization\" IS NOT NULL",
    )
    .bind(owner.account)
    .bind(owner.device)
    .bind(launches)
    .fetch_all(&mut *conn)
    .await?;
    let threads: Vec<Uuid> = roots.iter().map(|(_, thread)| *thread).collect();
    let below = turns::working_below(conn, owner.device, &threads).await?;
    let works = |thread: &Uuid| below.iter().any(|child| child.root == *thread);
    let left = roots.iter().filter(|(_, thread)| works(thread));
    Ok(left.map(|(launch, _)| *launch).collect())
}

/// Queues the end of each tree on the device that is asked for and has no command. One that expired comes
/// again after 10 seconds, then after twice that time, up to 85 minutes: the computer keeps each command that it
/// gets, so one for a program that nothing can end must not come often. The caller holds the device lock.
pub(super) async fn queue(
    conn: &mut PgConnection,
    owner: Owner,
    at: DateTime<Utc>,
) -> Result<(), Error> {
    if !can(conn, owner).await? {
        return Ok(());
    }
    let due: Vec<Uuid> = sqlx::query_scalar(
        "SELECT launch.launch_id FROM agent_threads.launches AS launch \
         CROSS JOIN LATERAL ( \
             SELECT count(*) AS sent, max(closed_at) AS closed, \
                    coalesce(bool_or(payload->>'kind' = 'stop_tree'), false) AS open \
             FROM agent_threads.remote_commands AS command \
             WHERE command.account_id = launch.account_id AND command.launch_id = launch.launch_id \
               AND command.kind = 'stop' AND command.created_at >= launch.tree_stop_asked_at \
         ) AS stops \
         WHERE launch.device_id = $1 AND launch.account_id = $2 \
           AND launch.tree_stop_asked_at IS NOT NULL \
           AND NOT launch.withdrawn AND launch.evidence = 'created' \
           AND NOT stops.open AND (stops.closed IS NULL OR stops.closed \
                + make_interval(secs => 5 * power(2, least(stops.sent, 10))) <= $3) \
         ORDER BY launch.tree_stop_asked_at, launch.launch_id",
    )
    .bind(owner.device)
    .bind(owner.account)
    .bind(at)
    .fetch_all(&mut *conn)
    .await?;
    for launch in due {
        match store::capacity(conn, owner.device, false).await {
            // Its place comes when the computer answers for an earlier command.
            Err(Error::Refused(_)) => return Ok(()),
            other => other?,
        }
        let command = Uuid::now_v7().to_string();
        let payload = Payload::StopTree;
        let fingerprint = store::fingerprint(conn, KEY, "tree-stop", &(launch, &payload)).await?;
        match insert(conn, (owner, launch, &command, at), &payload, fingerprint).await {
            // The row is written: a full store of receipts does not hold back a stop.
            Err(Error::Refused(_)) => {}
            other => other?,
        }
    }
    Ok(())
}

/// The computer answered. After a refusal the thread of the launch still gets its ordinary stop.
/// The threads below it have no other stop, so the hub remembers the refusal.
pub(super) async fn over(
    conn: &mut PgConnection,
    (owner, launch): (Owner, Uuid),
    refused: bool,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE agent_threads.launches SET tree_stop_asked_at = NULL, tree_stop_refused = $3 \
         WHERE account_id = $1 AND launch_id = $2",
    )
    .bind(owner.account)
    .bind(launch)
    .bind(refused)
    .execute(conn)
    .await?;
    Ok(())
}
