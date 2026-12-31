//! Thread summaries from enrolled devices (TH21), and of the runs of bots on the hub (TH193).

pub(in crate::fleet) mod any_device;
mod arrivals;
pub mod graphql;
pub(crate) mod handoffs;
pub mod managed;
pub(in crate::fleet) mod marks;
mod model;
pub mod provisioning;
pub(in crate::fleet) mod remote;
pub(crate) use remote::{HubPlace, MutationPace};
pub mod sessions;
mod store;
pub mod terms;
mod upload;

pub use arrivals::Arrivals;
pub(in crate::fleet) use model::LastTurn;
pub(in crate::fleet) use upload::{append, append_on_hub};

use chrono::{DateTime, Utc};
use daemon_core::wire::{ThreadSummaries, ThreadSummariesReceipt};
use sqlx::PgConnection;

use crate::ids::DeviceId;

// Leave five seconds for clock skew inside the installed brokers' delivery cap.
const WORKSPACE_DELIVERY_WINDOW: std::time::Duration = std::time::Duration::from_secs(10);

/// The caller holds the device row lock.
pub(in crate::fleet) async fn record_announced(
    tx: &mut PgConnection,
    device: DeviceId,
    batch: Option<&ThreadSummaries>,
    now: DateTime<Utc>,
) -> Result<Option<ThreadSummariesReceipt>, sqlx::Error> {
    let Some(batch) = batch else {
        return Ok(None);
    };
    let count_revision = store::publication::record_count(tx, device, batch).await?;
    let mut summaries = Vec::with_capacity(batch.summaries.len());
    for row in &batch.summaries {
        summaries.push(store::publication::record_summary(tx, device, row, now).await?);
    }
    Ok(Some(ThreadSummariesReceipt {
        count_revision,
        summaries,
    }))
}

/// Whether an agent thread on `device` works, or waits for a person. A state that the hub does
/// not know counts as work.
///
/// # Errors
/// Returns a store error if the threads cannot be read.
pub async fn at_work(db: &sqlx::PgPool, device: DeviceId) -> Result<bool, sqlx::Error> {
    store::at_work(db, device).await
}

/// Whether the Anima.ing of `device` can give a run the tools of the lead of a workstream (WKS-049), by
/// its last offer.
///
/// # Errors
/// Returns a store error if the offer cannot be read.
pub async fn gives_lead_tools(db: &sqlx::PgPool, device: DeviceId) -> Result<bool, sqlx::Error> {
    remote::tools::gives_lead_tools(db, device.into()).await
}

/// Whether "Threads may start here" (TH33) was on at the last claim of `device`, with `folder`
/// of `project` for `program` (the K10 word, `claude_code` or `codex`) in its list: the switch
/// of a node that a bot of Code needs (THR-264, OD-THR133). `None` when the device never offered a
/// start; `Some(false)` for a program that K10 does not know.
///
/// # Errors
/// Returns a store error if the offer cannot be read.
pub async fn threads_here(
    db: &sqlx::PgPool,
    device: DeviceId,
    (project, folder, program): (uuid::Uuid, &str, &str),
) -> Result<Option<bool>, sqlx::Error> {
    let program = match program {
        "claude_code" => remote::Program::ClaudeCode,
        "codex" => remote::Program::Codex,
        _ => return Ok(Some(false)),
    };
    let pair = remote::Pair {
        project,
        folder: folder.to_owned(),
        program,
    };
    remote::threads_here(db, device.into(), &pair).await
}

/// The final message of the thread `thread` of `device` (`None` for a thread on the hub, R-778):
/// the text of the last message of the agent itself, when no request to the person comes after
/// it. `None` when the hub holds no such message: the thread asked the person last, said nothing,
/// or its node does not share its entries (OD-THR19). The reply of a run of a bot (THR-270).
///
/// # Errors
/// Returns a store error if the entries cannot be read.
pub(in crate::fleet) async fn final_message(
    db: &sqlx::PgPool,
    thread: uuid::Uuid,
    device: Option<DeviceId>,
) -> Result<Option<String>, sqlx::Error> {
    store::final_message(db, thread, device.map(Into::into)).await
}

/// The last turn of the thread `thread` of `device`: whether a run of a bot on a node ended, and how
/// (THR-265, THR-270). `None` when the hub does not hold the thread.
///
/// # Errors
/// Returns a store error if the thread cannot be read.
pub(in crate::fleet) async fn last_turn(
    db: &sqlx::PgPool,
    thread: uuid::Uuid,
    device: DeviceId,
) -> Result<Option<LastTurn>, sqlx::Error> {
    store::turns::last_turn(db, thread, device).await
}

/// Whether the thread had a turn, or is not idle.
///
/// # Errors
/// Returns a store error if the thread cannot be read.
pub(in crate::fleet) async fn began(
    db: &sqlx::PgPool,
    thread: uuid::Uuid,
) -> Result<bool, sqlx::Error> {
    store::turns::began(db, thread).await
}

/// The nodes that offer a start of `pair.program` for `pair.project` to `account` now, each once,
/// with the first of its folders by name: the nodes that "any device" may pick (THR-291). The
/// folder of `pair` is not read.
///
/// # Errors
/// Returns a store error if the offers cannot be read.
pub(in crate::fleet) async fn offering_nodes(
    db: &sqlx::PgPool,
    account: uuid::Uuid,
    pair: &remote::Pair,
) -> Result<Vec<(DeviceId, String)>, remote::Error> {
    let mut nodes: std::collections::BTreeMap<uuid::Uuid, String> =
        std::collections::BTreeMap::new();
    for target in remote::targets(db, account).await? {
        if target.pair.project != pair.project || target.pair.program != pair.program {
            continue;
        }
        nodes
            .entry(target.device)
            .and_modify(|folder| {
                if target.pair.folder < *folder {
                    folder.clone_from(&target.pair.folder);
                }
            })
            .or_insert(target.pair.folder);
    }
    Ok(nodes
        .into_iter()
        .map(|(device, folder)| (device.into(), folder))
        .collect())
}

/// The count of active threads of Code on each of `devices`: the load of a node in the pick of
/// "any device" (THR-291). A device with none counts 0.
///
/// # Errors
/// Returns a store error if the threads cannot be counted.
pub(in crate::fleet) async fn active_threads(
    db: &sqlx::PgPool,
    devices: &[DeviceId],
) -> Result<std::collections::HashMap<DeviceId, u32>, sqlx::Error> {
    let ids: Vec<uuid::Uuid> = devices.iter().copied().map(Into::into).collect();
    let counts = store::active_threads(db, &ids).await?;
    Ok(counts
        .into_iter()
        .map(|(device, count)| (device.into(), u32::try_from(count).unwrap_or(u32::MAX)))
        .collect())
}

/// Expires pending remote work and resolves publication deadlines.
///
/// # Errors
/// Returns a store error if the sweep cannot complete.
pub async fn sweep_remote(db: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    provisioning::expire_idle(db).await?;
    remote::sweep(db).await.map_err(|error| match error {
        remote::Error::Database(error) => error,
        _ => sqlx::Error::Protocol("remote thread sweep failed".to_owned()),
    })
}

pub(crate) use remote::Stopping;

/// Stops `launches` for good (WKS-054, WKS-055): one that no computer claimed never starts, and each other
/// one ends when its computer shows its process, also after a long time. A repeat keeps the first stop.
///
/// # Errors
/// Returns a store error if a stop cannot be written.
pub(crate) async fn stop_launches(
    conn: &mut PgConnection,
    launches: &[uuid::Uuid],
) -> Result<Stopping, sqlx::Error> {
    remote::stop(conn, launches)
        .await
        .map_err(|error| match error {
            remote::Error::Database(error) => error,
            _ => sqlx::Error::Protocol("the stop of remote threads failed".to_owned()),
        })
}

/// Whether the launch on `device` still may run the thread that its holder reserved: the person took
/// neither the sharing nor the device away, and no evidence says that the thread did not start. It
/// takes no lock (the call of a lead, WKS-014).
///
/// # Errors
/// Returns a store error if the launch cannot be read.
pub(crate) async fn may_run(
    db: impl sqlx::PgExecutor<'_>,
    device: DeviceId,
    launch_and_thread: (uuid::Uuid, uuid::Uuid),
) -> Result<bool, sqlx::Error> {
    remote::may_run(db, device, launch_and_thread).await
}

/// What a thread does now, as its last summary said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Activity {
    /// It has a turn. A state that the hub does not know counts as work, as in [`at_work`].
    Works,
    /// It has a request that only the person answers.
    Asks,
    /// It is idle or it stopped.
    Rests,
}

/// The activity of each of `threads` that the hub has a summary of: the pieces of a workstream
/// (WKS-006).
///
/// # Errors
/// Returns a store error if the summaries cannot be read.
pub(crate) async fn activity(
    db: impl sqlx::PgExecutor<'_>,
    threads: &[uuid::Uuid],
) -> Result<std::collections::HashMap<uuid::Uuid, Activity>, sqlx::Error> {
    let states = store::states(db, threads).await?;
    Ok(states
        .into_iter()
        .map(|(thread, state)| {
            let activity = match state.as_str() {
                "needs_you" => Activity::Asks,
                "idle" | "stopped" => Activity::Rests,
                _ => Activity::Works,
            };
            (thread, activity)
        })
        .collect())
}
