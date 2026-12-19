//! The witness of the H173 model (see `ledger.rs` for the assumptions and when to delete it): the
//! rollback-resistant record of each attempt outside both stores, and the queries that compare
//! the stores with it.

use uuid::Uuid;

use super::ledger::Draft;

/// One attempt as the witness recorded it before either store.
#[derive(sqlx::FromRow)]
pub(super) struct Entry {
    pub sequence: i64,
    pub attempt_id: Uuid,
    pub canonical_name: String,
    pub requester_id: Uuid,
    pub connection_id: Uuid,
    pub receipt_id: Uuid,
    pub snapshot: String,
    pub ingress_receipt: Uuid,
}

impl Entry {
    /// Whether a draft repeats this attempt with the same requester, connection and snapshot.
    pub fn retried_by(&self, draft: &Draft<'_>) -> bool {
        (
            self.attempt_id,
            self.requester_id,
            self.connection_id,
            self.ingress_receipt,
        ) == (
            draft.attempt,
            draft.requester,
            draft.connection,
            draft.ingress,
        ) && self.snapshot == draft.snapshot
    }
}

/// The witnessed attempts that are not retired, and not both sealed and present in both stores.
pub(super) const UNCERTAIN: &str =
    "select e.sequence, e.attempt_id, e.canonical_name, e.requester_id,
        e.connection_id, e.receipt_id, e.snapshot, e.ingress_receipt
    from h173_witness.entries e
    where e.retired_session is null and not (e.sealed
        and exists (select from h173_recovery.holds h
                    where h.attempt_id = e.attempt_id and h.sequence = e.sequence)
        and exists (select from h173_receipts.receipts r
                    where r.id = e.receipt_id and r.sequence = e.sequence))
    order by e.sequence";

/// Whether a store holds a row that the witness never recorded.
pub(super) const FOREIGN: &str = "select exists (select from h173_recovery.holds h where not exists
        (select from h173_witness.entries e where e.attempt_id = h.attempt_id and e.sequence = h.sequence))
    or exists (select from h173_receipts.receipts r where not exists
        (select from h173_witness.entries e where e.receipt_id = r.id and e.sequence = r.sequence))";
