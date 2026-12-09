//! Thread summaries from enrolled devices (TH21), and of the runs of bots on the hub (TH193).

pub mod graphql;
pub(crate) mod handoffs;
pub mod managed;
mod model;
pub mod provisioning;
pub(in crate::fleet) mod remote;
pub(crate) use remote::{HubPlace, MutationPace};
mod question;
pub mod sessions;
mod store;
mod upload;

pub(in crate::fleet) use upload::{append, append_on_hub};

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
) -> Result<Option<ThreadSummariesReceipt>, sqlx::Error> {
    let Some(batch) = batch else {
        return Ok(None);
    };
    let count_revision = store::record_count(tx, device, batch).await?;
    let mut summaries = Vec::with_capacity(batch.summaries.len());
    for row in &batch.summaries {
        summaries.push(store::record_summary(tx, device, row).await?);
    }
    Ok(Some(ThreadSummariesReceipt {
        count_revision,
        summaries,
    }))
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

/// Expires pending remote work and resolves publication deadlines.
///
/// # Errors
/// Returns a store error if the sweep cannot complete.
pub async fn sweep_remote(db: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    remote::sweep(db).await.map_err(|error| match error {
        remote::Error::Database(error) => error,
        _ => sqlx::Error::Protocol("remote thread sweep failed".to_owned()),
    })
}
