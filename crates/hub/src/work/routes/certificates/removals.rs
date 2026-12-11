//! The records of challenges that the hub wrote and has not removed yet (Section 12.5, task H22).
//! The flow keeps a record here as soon as the zone gives its identifier and forgets it when the
//! zone removed it, so a record that a restart or a failed removal left behind is removed before
//! the next order. [`StoredRemovals`] keeps them in the database of the hub.

use async_trait::async_trait;
use sqlx::PgPool;

use super::{IssueError, dns01::RecordId};
use crate::work::routes::store;

/// The records of one zone that wait for removal.
#[async_trait]
pub trait PendingRemovals: Send + Sync {
    /// Each record that waits, oldest first.
    async fn waiting(&self) -> Result<Vec<RecordId>, IssueError>;
    /// Keeps a record that the hub wrote.
    async fn keep(&self, record: &RecordId) -> Result<(), IssueError>;
    /// Forgets a record that the zone removed.
    async fn forget(&self, record: &RecordId) -> Result<(), IssueError>;
}

/// The records of the zone `zone` in the table `routes.acme_challenge_record`.
pub struct StoredRemovals {
    pub db: PgPool,
    pub zone: String,
}

#[async_trait]
impl PendingRemovals for StoredRemovals {
    /// A row whose identifier is not one is skipped: the flow never wrote it.
    async fn waiting(&self) -> Result<Vec<RecordId>, IssueError> {
        let rows = store::challenge_records(&self.db, &self.zone)
            .await
            .map_err(|_| IssueError::Records)?;
        Ok(rows.iter().filter_map(|id| RecordId::parse(id)).collect())
    }

    async fn keep(&self, record: &RecordId) -> Result<(), IssueError> {
        store::keep_challenge_record(&self.db, &self.zone, record.as_str())
            .await
            .map_err(|_| IssueError::Records)
    }

    async fn forget(&self, record: &RecordId) -> Result<(), IssueError> {
        store::forget_challenge_record(&self.db, &self.zone, record.as_str())
            .await
            .map_err(|_| IssueError::Records)
    }
}
