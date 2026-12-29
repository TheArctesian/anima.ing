use chrono::{DateTime, Utc};
use daemon_core::wire::{ThreadEntry, ThreadSummary, ThreadUpload, ThreadUploadReceipt};
use sqlx::PgConnection;
use uuid::Uuid;

use super::store::{self, publication};
use crate::ids::DeviceId;

/// The caller holds the device's lock; a gap returns `None` and a retry acknowledges the held sequence.
pub(in crate::fleet) async fn append(
    tx: &mut PgConnection,
    device: DeviceId,
    upload: &ThreadUpload,
    now: DateTime<Utc>,
) -> Result<Option<ThreadUploadReceipt>, sqlx::Error> {
    if upload.entries.is_empty() {
        return Ok(None);
    }
    let receipt = publication::record_summary(tx, device, &upload.summary, now).await?;
    entries(tx, receipt.id, &upload.entries).await
}

/// Writes a batch of the thread of the run `run` on the hub (K12 Section 7.3, R-778): the
/// thread has the ID of the run and no device. The caller checked the batch as a device's upload
/// is checked; a gap returns `None`.
pub(in crate::fleet) async fn append_on_hub(
    tx: &mut PgConnection,
    run: Uuid,
    summary: &ThreadSummary,
    batch: &[ThreadEntry],
) -> Result<Option<ThreadUploadReceipt>, sqlx::Error> {
    if batch.is_empty() || summary.runner_id != run {
        return Ok(None);
    }
    publication::record_hub_summary(tx, summary).await?;
    entries(tx, run, batch).await
}

async fn entries(
    tx: &mut PgConnection,
    id: Uuid,
    batch: &[ThreadEntry],
) -> Result<Option<ThreadUploadReceipt>, sqlx::Error> {
    let Some(first) = batch.first() else {
        return Ok(None);
    };
    let mut last_sequence = store::last_sequence(tx, id).await?;
    if first.sequence > last_sequence + 1 {
        return Ok(None);
    }
    for entry in batch {
        if entry.sequence <= last_sequence {
            continue;
        }
        store::insert_entry(tx, id, entry).await?;
        last_sequence = entry.sequence;
    }
    Ok(Some(ThreadUploadReceipt { id, last_sequence }))
}
