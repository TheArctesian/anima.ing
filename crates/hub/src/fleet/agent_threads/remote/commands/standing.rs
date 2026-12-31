//! A stop with no end time for the launches that the hub made (WKS-054 to WKS-056). The hub keeps it on
//! the launch, and gives the computer the ordinary `stop` when it shows a live process of that launch. A
//! computer that is off gets it when it is back.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    KEY, LiveStop, Payload,
    closing::{cancel_prompts, close_control},
    insert,
    naming::name,
    offered, pick, trees,
};
use crate::fleet::agent_threads::remote::{Error, Owner, attempt, control, store};

/// A computer that has a stop answers in this time. After it, the hub gives a new one: a stop of a process
/// that ended does nothing.
const ANSWERED_WITHIN: TimeDelta = TimeDelta::seconds(60);

/// What a stop of launches did, by the IDs of their threads.
#[derive(Debug, Default)]
pub(crate) struct Stopping {
    /// Their computer has the stop, or gets it at its next poll.
    pub stopped: Vec<Uuid>,
    /// They work, and their computer cannot get the stop now: it is off, it shows no process, or it still
    /// answers for 32 earlier commands.
    pub waiting: Vec<Uuid>,
    /// They work, and the hub cannot control them.
    pub out_of_reach: Vec<Uuid>,
    /// The launches that the hub does not have.
    pub unknown: Vec<Uuid>,
}

/// Refuses each of `launches` that no computer claimed, and keeps a stop for each other one that can
/// have a thread. The locks of the devices are taken in the order of their IDs.
pub(in crate::fleet::agent_threads) async fn stop(
    conn: &mut PgConnection,
    launches: &[Uuid],
) -> Result<Stopping, Error> {
    let account = store::operator(conn).await?;
    let known: Vec<(Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT launch_id, CASE WHEN device_removed_at IS NULL THEN device_id END \
         FROM agent_threads.launches WHERE account_id = $1 AND launch_id = ANY($2)",
    )
    .bind(account)
    .bind(launches)
    .fetch_all(&mut *conn)
    .await?;
    let unknown = launches
        .iter()
        .filter(|launch| known.iter().all(|(id, _)| id != *launch));
    let mut stopping = Stopping {
        unknown: unknown.copied().collect(),
        ..Stopping::default()
    };
    let mut devices: Vec<Uuid> = known.iter().filter_map(|(_, device)| *device).collect();
    devices.sort_unstable();
    devices.dedup();
    for device in devices {
        match store::lock_existing(conn, device).await {
            // The person removed it at this moment, and a removed device gets no work.
            Err(Error::Refused("THREAD_NOT_FOUND")) => continue,
            other => other?,
        }
        let owner = Owner { account, device };
        let at = store::now(conn).await?;
        ask(conn, (owner, at), launches).await?;
        trees::ask(conn, (owner, at), launches).await?;
        queue(conn, owner, at).await?;
        if trees::on(conn, owner, at).await? {
            trees::queue(conn, owner, at).await?;
        }
        name(conn, (owner, at), launches, &mut stopping).await?;
    }
    Ok(stopping)
}

async fn ask(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    launches: &[Uuid],
) -> Result<(), Error> {
    let unclaimed: Vec<Uuid> = sqlx::query_scalar(
        "SELECT launch_id FROM agent_threads.launches WHERE account_id = $1 AND device_id = $2 \
         AND launch_id = ANY($3) AND claimed_at IS NULL AND evidence IS NULL",
    )
    .bind(owner.account)
    .bind(owner.device)
    .bind(launches)
    .fetch_all(&mut *conn)
    .await?;
    for launch in unclaimed {
        attempt::refuse_unclaimed(conn, (owner, launch)).await?;
    }
    let asked: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE agent_threads.launches SET stop_asked_at = $4 \
         WHERE account_id = $1 AND device_id = $2 AND launch_id = ANY($3) AND stop_asked_at IS NULL \
           AND NOT control_closed AND NOT withdrawn AND (evidence IS NULL OR evidence = 'created') \
         RETURNING launch_id",
    )
    .bind(owner.account)
    .bind(owner.device)
    .bind(launches)
    .bind(at)
    .fetch_all(&mut *conn)
    .await?;
    for launch in asked {
        cancel_prompts(conn, owner, launch).await?;
    }
    Ok(())
}

/// Queues the end of each live process on the device whose launch has a standing stop. A stop that was
/// refused or that expired is queued again after 10 seconds, then after twice that time, up to 320
/// seconds. The caller holds the device lock.
pub(super) async fn queue(
    conn: &mut PgConnection,
    owner: Owner,
    at: DateTime<Utc>,
) -> Result<(), Error> {
    give_up_unanswered(conn, owner, at).await?;
    let whole = trees::can(conn, owner).await?;
    let due: Vec<(Uuid, bool)> = sqlx::query_as(
        "SELECT launch.launch_id, summary.state = 'stopped' FROM agent_threads.launches AS launch \
         JOIN agent_threads.summaries AS summary ON summary.id = launch.thread_id \
         CROSS JOIN LATERAL ( \
             SELECT count(*) AS sent, max(closed_at) AS closed, \
                    coalesce(bool_or(payload->'target'->>'kind' = 'end'), false) AS open \
             FROM agent_threads.remote_commands AS command \
             WHERE command.account_id = launch.account_id AND command.launch_id = launch.launch_id \
               AND command.kind = 'stop' AND command.created_at >= launch.stop_asked_at \
         ) AS stops \
         WHERE launch.device_id = $1 AND launch.account_id = $2 AND launch.stop_asked_at IS NOT NULL \
           AND NOT launch.control_closed AND NOT launch.withdrawn AND launch.evidence = 'created' \
           AND (summary.state = 'stopped' OR ((launch.tree_stop_asked_at IS NULL OR NOT $4) \
               AND NOT stops.open AND (stops.closed IS NULL OR stops.closed \
                   + make_interval(secs => 5 * power(2, least(stops.sent, 6))) <= $3))) \
         ORDER BY launch.stop_asked_at, launch.launch_id",
    )
    .bind(owner.device)
    .bind(owner.account)
    .bind(at)
    .bind(whole)
    .fetch_all(&mut *conn)
    .await?;
    for (launch, ended) in due {
        if ended {
            // A person can start it again at the computer: that is not the agent that was stopped.
            close_control(conn, owner, launch).await?;
        } else {
            end(conn, (owner, at), launch).await?;
        }
    }
    Ok(())
}

/// Closes each stop of a stopped launch that the computer got and did not answer, so that it holds back
/// neither the next one nor the commands of other threads.
async fn give_up_unanswered(
    conn: &mut PgConnection,
    owner: Owner,
    at: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE agent_threads.remote_commands AS command \
         SET state = 'expired', payload = NULL, closed_at = $3 \
         FROM agent_threads.launches AS launch \
         WHERE command.account_id = $1 AND command.device_id = $2 AND command.kind = 'stop' \
           AND command.state = 'delivered' AND command.delivered_at <= $4 \
           AND launch.account_id = command.account_id AND launch.launch_id = command.launch_id \
           AND launch.stop_asked_at IS NOT NULL",
    )
    .bind(owner.account)
    .bind(owner.device)
    .bind(at)
    .bind(at - ANSWERED_WITHIN)
    .execute(conn)
    .await?;
    Ok(())
}

async fn end(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    launch: Uuid,
) -> Result<(), Error> {
    let Some(offer) = control::live(conn, owner, launch, at).await? else {
        return Ok(());
    };
    let Some(target) = pick(&offer.stop_targets, LiveStop::End) else {
        return Ok(());
    };
    let payload = Payload::Stop { target };
    if !offered(&offer, &payload) {
        return Ok(());
    }
    match store::capacity(conn, owner.device, false).await {
        // Its place comes when the computer answers for an earlier command.
        Err(Error::Refused(_)) => return Ok(()),
        other => other?,
    }
    let command = Uuid::now_v7().to_string();
    let fingerprint = store::fingerprint(conn, KEY, "standing-stop", &(launch, &payload)).await?;
    match insert(conn, (owner, launch, &command, at), &payload, fingerprint).await {
        // The row is written: a full store of receipts does not hold back a stop.
        Err(Error::Refused(_)) => Ok(()),
        other => other,
    }
}
