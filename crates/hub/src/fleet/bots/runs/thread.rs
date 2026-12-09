//! The thread of a run on the hub (K12 Section 7.3, R-NEW-botruns): each `events` batch of the
//! runner is checked as the upload of a device is checked (K8 Section 4.2), written as the entries
//! of the thread whose ID is the ID of the run, and then acknowledged.

use anima_runner_channel::message::from_runner::Events;
use daemon_core::wire::{ThreadEntry, ThreadSummary, ThreadUpload};
use uuid::Uuid;

use super::super::Error;
use super::Running;
use crate::fleet::agent_threads;

/// The batch as a device's upload, when it parses and fits the limits of K8 Section 4.2, names
/// the run as its runner and ends at the sequence that the frame names.
pub(super) fn batch(run: Uuid, events: Events) -> Option<ThreadUpload> {
    let summary: ThreadSummary = serde_json::from_value(events.summary).ok()?;
    let entries = events
        .entries
        .into_iter()
        .map(serde_json::from_value)
        .collect::<Result<Vec<ThreadEntry>, _>>()
        .ok()?;
    let upload = ThreadUpload {
        device: run,
        summary,
        entries,
    };
    let last = upload.entries.last()?.sequence;
    let fits = upload.fits()
        && upload.summary.runner_id == run
        && u64::try_from(last).is_ok_and(|last| last == events.sequence);
    fits.then_some(upload)
}

/// Writes `events` of `run` and gives the sequence to acknowledge: the last stored entry, or the
/// sequence of the frame for a batch that cannot be stored, so that the runner frees it.
pub(super) async fn keep(running: &Running, run: Uuid, events: Events) -> Result<u64, Error> {
    let sequence = events.sequence;
    let Some(upload) = batch(run, events) else {
        tracing::warn!(job = "bot_runs", "a batch of events of a run was malformed");
        return Ok(sequence);
    };
    let mut tx = running.pool.begin().await?;
    let receipt =
        agent_threads::append_on_hub(&mut tx, run, &upload.summary, &upload.entries).await?;
    tx.commit().await?;
    Ok(receipt.map_or(sequence, |receipt| {
        u64::try_from(receipt.last_sequence).unwrap_or(sequence)
    }))
}
