//! Which threads a stop of launches reaches, and which it does not (WKS-057, WKS-058): the threads of the
//! launches, and each thread that one of their agents started.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{standing::Stopping, trees};
use crate::fleet::agent_threads::{
    remote::{Error, Owner},
    store::turns,
};

#[derive(sqlx::FromRow)]
struct Launched {
    thread: Uuid,
    works: bool,
    #[sqlx(flatten)]
    own: OwnStop,
    #[sqlx(flatten)]
    tree: TreeStop,
}

/// The ordinary stop of the thread.
#[derive(sqlx::FromRow)]
struct OwnStop {
    /// Its computer has the stop, or gets it at its next poll.
    sent: bool,
    /// The hub controls it, so that a stop can come later.
    reachable: bool,
}

/// The end of the thread with each thread below it.
#[derive(sqlx::FromRow)]
struct TreeStop {
    /// Its computer has the command, or gets it at its next poll.
    tree_sent: bool,
    /// It has, or the command can come later.
    tree_asked: bool,
}

/// Puts each thread of `launches` on the device of `owner` that works, and each working thread below one,
/// in the list of `stopping` that says what becomes of it.
pub(super) async fn name(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    launches: &[Uuid],
    stopping: &mut Stopping,
) -> Result<(), Error> {
    let whole = trees::can(conn, owner).await?;
    let threads = launched(conn, (owner, at), launches).await?;
    for one in threads.iter().filter(|one| one.works) {
        place(
            (
                one.own.sent || (whole && one.tree.tree_sent),
                one.own.reachable,
            ),
            stopping,
        )
        .push(one.thread);
    }
    let roots: Vec<Uuid> = threads.iter().map(|one| one.thread).collect();
    for child in turns::working_below(conn, owner.device, &roots).await? {
        let Some(root) = threads.iter().find(|one| one.thread == child.root) else {
            continue;
        };
        let (sent, asked) = (whole && root.tree.tree_sent, whole && root.tree.tree_asked);
        place((sent, asked), stopping).push(child.id);
    }
    Ok(())
}

const fn place((sent, reachable): (bool, bool), stopping: &mut Stopping) -> &mut Vec<Uuid> {
    if sent {
        &mut stopping.stopped
    } else if reachable {
        &mut stopping.waiting
    } else {
        &mut stopping.out_of_reach
    }
}

async fn launched(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    launches: &[Uuid],
) -> Result<Vec<Launched>, Error> {
    let on = trees::on(conn, owner, at).await?;
    let threads = sqlx::query_as(
        "SELECT summary.id AS thread, \
                NOT launch.control_closed AND summary.state NOT IN ('idle', 'stopped') AS works, \
                launch.stop_asked_at IS NOT NULL AND NOT launch.withdrawn AND NOT launch.control_closed \
                    AND launch.publication IS DISTINCT FROM 'timed_out' AS reachable, \
                EXISTS (SELECT FROM agent_threads.remote_commands AS command \
                        WHERE command.account_id = launch.account_id \
                          AND command.launch_id = launch.launch_id AND command.kind = 'stop' \
                          AND command.payload->'target'->>'kind' = 'end' \
                          AND (command.state = 'delivered' OR EXISTS ( \
                              SELECT FROM agent_threads.control_offers AS shown \
                              WHERE shown.account_id = launch.account_id \
                                AND shown.launch_id = launch.launch_id \
                                AND shown.offer IS NOT NULL AND shown.expires_at > $4))) AS sent, \
                launch.tree_stop_asked_at IS NOT NULL AND EXISTS ( \
                    SELECT FROM agent_threads.remote_commands AS command \
                    WHERE command.account_id = launch.account_id \
                      AND command.launch_id = launch.launch_id \
                      AND command.payload->>'kind' = 'stop_tree' \
                      AND (command.state = 'delivered' OR $5)) AS tree_sent, \
                launch.tree_stop_asked_at IS NOT NULL AND NOT launch.withdrawn AS tree_asked \
         FROM agent_threads.launches AS launch \
         JOIN agent_threads.summaries AS summary \
           ON summary.device_id = launch.device_id AND summary.runner_id = launch.runner_id \
         WHERE launch.account_id = $1 AND launch.device_id = $2 AND launch.launch_id = ANY($3) \
           AND launch.\"authorization\" IS NOT NULL \
         ORDER BY summary.id",
    )
    .bind(owner.account)
    .bind(owner.device)
    .bind(launches)
    .bind(at)
    .bind(on)
    .fetch_all(conn)
    .await?;
    Ok(threads)
}
