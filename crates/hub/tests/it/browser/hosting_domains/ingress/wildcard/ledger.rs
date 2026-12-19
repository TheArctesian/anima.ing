//! H173 model of the proposed hostname draft of H118 and H119. It is no Hub code: the tests that
//! use it check the proposed design, not the Hub. They reproduce the restore counterexamples on the
//! disposable schema of `hostname_holds.sql`. Delete the model and its tests when the tests of a
//! real hostname hold land.
//!
//! Assumptions: one writer at a time, and no live writer during a restore. A restore replaces one
//! whole store with an older copy of it. The witness is append-only, never restored, durable before
//! the store writes, and its sequence only increases. An interruption stops after a whole step. The
//! requester credential is its row in `access.api_tokens`, which revocation deletes. The snapshot is
//! the H117 preview digest and the H116 receipt of the reviewed ingress revision; the receipt must
//! be the newest confirmed revision of its connection. A Hub has one operator account, so the model
//! keys independence on synthetic browser sessions of that operator, and `verified` stands for a
//! fresh authenticator code that the model does not check. There is no DNS conflict, delegation or
//! hold expiry.

use sqlx::PgPool;
use uuid::Uuid;

use super::{
    admission::{active, canonical, current},
    witness::{Entry, FOREIGN, UNCERTAIN},
};

/// One requested hostname under one connection, with its reviewed snapshot.
#[derive(Clone, Copy, Debug)]
pub(super) struct Draft<'a> {
    pub attempt: Uuid,
    pub requester: Uuid,
    pub connection: Uuid,
    pub name: &'a str,
    /// The H117 preview digest.
    pub snapshot: &'a str,
    /// The H116 receipt of the reviewed ingress revision.
    pub ingress: Uuid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    Unauthenticated,
    Protected,
    Invalid,
    StaleEvidence,
    Held,
    /// No authority outside both stores, or uncertainty wider than one name and one attempt.
    RecoveryUnverified,
    NameUncertain,
    NotIndependent,
    NotRetirable,
    /// The test stopped the commit after a step.
    Interrupted,
}

/// The commit steps, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Intent,
    Hold,
    Receipt,
    Seal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Guard {
    Unguarded,
    Absent,
    Witness,
}

pub(super) struct Ledger<'a> {
    pool: &'a PgPool,
    guard: Guard,
}

/// The hold of a name, with the snapshot of its witness entry if one exists.
#[derive(sqlx::FromRow)]
struct Hold {
    attempt_id: Uuid,
    requester_id: Uuid,
    connection_id: Uuid,
    snapshot: Option<String>,
    ingress_receipt: Option<Uuid>,
}

impl<'a> Ledger<'a> {
    /// The counterexample design: the hold alone excludes a second draft.
    pub fn unguarded(pool: &'a PgPool) -> Self {
        Self {
            pool,
            guard: Guard::Unguarded,
        }
    }

    /// The proposed design on a Hub with no rollback-resistant authority.
    pub fn without_witness(pool: &'a PgPool) -> Self {
        Self {
            pool,
            guard: Guard::Absent,
        }
    }

    /// The proposed design with the witness outside both stores.
    pub fn witnessed(pool: &'a PgPool) -> Self {
        Self {
            pool,
            guard: Guard::Witness,
        }
    }

    pub async fn draft(&self, draft: Draft<'_>, stop: Option<Step>) -> Result<Uuid, Refusal> {
        if !active(self.pool, draft.requester).await {
            return Err(Refusal::Unauthenticated);
        }
        let name = canonical(draft.name)?;
        if !current(self.pool, draft.connection, draft.ingress).await {
            return Err(Refusal::StaleEvidence);
        }
        match self.guard {
            Guard::Absent => return Err(Refusal::RecoveryUnverified),
            Guard::Witness => {
                if let Some(receipt) = self.recover(&draft, &name).await? {
                    return Ok(receipt);
                }
            }
            Guard::Unguarded => {}
        }
        if let Some(receipt) = self.replay(&draft, &name).await? {
            return Ok(receipt);
        }
        self.commit(&draft, &name, stop).await
    }

    async fn recover(&self, draft: &Draft<'_>, name: &str) -> Result<Option<Uuid>, Refusal> {
        let foreign: bool = sqlx::query_scalar(FOREIGN)
            .fetch_one(self.pool)
            .await
            .unwrap();
        let uncertain: Vec<Entry> = sqlx::query_as(UNCERTAIN)
            .fetch_all(self.pool)
            .await
            .unwrap();
        if foreign || (uncertain.len() > 1 && !self.covered(&uncertain).await) {
            return Err(Refusal::RecoveryUnverified);
        }
        let Some(entry) = uncertain
            .into_iter()
            .find(|entry| entry.canonical_name == name)
        else {
            return Ok(None);
        };
        if !entry.retried_by(draft) {
            return Err(Refusal::NameUncertain);
        }
        self.complete(&entry).await;
        Ok(Some(entry.receipt_id))
    }

    async fn covered(&self, uncertain: &[Entry]) -> bool {
        let attempts: Vec<Uuid> = uncertain.iter().map(|entry| entry.attempt_id).collect();
        sqlx::query_scalar(
            "select exists (select from h173_witness.recoveries
             where confirmed_session is not null and uncertain @> $1)",
        )
        .bind(attempts)
        .fetch_one(self.pool)
        .await
        .unwrap()
    }

    async fn replay(&self, draft: &Draft<'_>, name: &str) -> Result<Option<Uuid>, Refusal> {
        let held: Option<Hold> = sqlx::query_as(
            "select h.attempt_id, h.requester_id, h.connection_id, e.snapshot, e.ingress_receipt
             from h173_recovery.holds h
             left join h173_witness.entries e on e.attempt_id = h.attempt_id
             where h.canonical_name = $1",
        )
        .bind(name)
        .fetch_optional(self.pool)
        .await
        .unwrap();
        let Some(held) = held else {
            return Ok(None);
        };
        let reviewed = (held.snapshot.as_deref(), held.ingress_receipt)
            == (Some(draft.snapshot), Some(draft.ingress));
        let same = (held.attempt_id, held.requester_id, held.connection_id)
            == (draft.attempt, draft.requester, draft.connection)
            && (self.guard == Guard::Unguarded || reviewed);
        if !same {
            return Err(Refusal::Held);
        }
        let receipt =
            sqlx::query_scalar("select id from h173_receipts.receipts where attempt_id = $1")
                .bind(held.attempt_id)
                .fetch_optional(self.pool)
                .await
                .unwrap();
        receipt.map(Some).ok_or(Refusal::Held)
    }

    async fn commit(
        &self,
        draft: &Draft<'_>,
        name: &str,
        stop: Option<Step>,
    ) -> Result<Uuid, Refusal> {
        let receipt = Uuid::new_v4();
        let sequence = if self.guard == Guard::Witness {
            let sequence = self.intend(draft, name, receipt).await;
            stopped(stop, Step::Intent)?;
            sequence
        } else {
            0
        };
        if !self.hold(draft, name, sequence).await {
            return Err(Refusal::Held);
        }
        stopped(stop, Step::Hold)?;
        self.receipt(draft, name, (receipt, sequence)).await;
        stopped(stop, Step::Receipt)?;
        self.seal(draft.attempt).await;
        stopped(stop, Step::Seal)?;
        Ok(receipt)
    }

    async fn intend(&self, draft: &Draft<'_>, name: &str, receipt: Uuid) -> i64 {
        sqlx::query_scalar(
            "insert into h173_witness.entries (sequence, attempt_id, canonical_name, requester_id,
                connection_id, receipt_id, snapshot, ingress_receipt)
             select coalesce(max(sequence), 0) + 1, $1, $2, $3, $4, $5, $6, $7
             from h173_witness.entries
             returning sequence",
        )
        .bind(draft.attempt)
        .bind(name)
        .bind(draft.requester)
        .bind(draft.connection)
        .bind(receipt)
        .bind(draft.snapshot)
        .bind(draft.ingress)
        .fetch_one(self.pool)
        .await
        .unwrap()
    }

    /// Whether the hold is written now or was already this attempt's.
    async fn hold(&self, draft: &Draft<'_>, name: &str, sequence: i64) -> bool {
        sqlx::query(
            "insert into h173_recovery.holds values ($1, $2, $3, $4, $5) on conflict do nothing",
        )
        .bind(name)
        .bind(draft.attempt)
        .bind(draft.requester)
        .bind(draft.connection)
        .bind(sequence)
        .execute(self.pool)
        .await
        .unwrap()
        .rows_affected()
            == 1
    }

    async fn receipt(&self, draft: &Draft<'_>, name: &str, (id, sequence): (Uuid, i64)) {
        sqlx::query(
            "insert into h173_receipts.receipts values ($1, $2, $3, $4, $5, $6)
             on conflict do nothing",
        )
        .bind(id)
        .bind(draft.attempt)
        .bind(name)
        .bind(draft.requester)
        .bind(draft.connection)
        .bind(sequence)
        .execute(self.pool)
        .await
        .unwrap();
    }

    async fn seal(&self, attempt: Uuid) {
        if self.guard == Guard::Witness {
            sqlx::query("update h173_witness.entries set sealed = true where attempt_id = $1")
                .bind(attempt)
                .execute(self.pool)
                .await
                .unwrap();
        }
    }

    /// Writes the witnessed hold and receipt again with their original IDs, then seals them.
    async fn complete(&self, entry: &Entry) {
        let draft = Draft {
            attempt: entry.attempt_id,
            requester: entry.requester_id,
            connection: entry.connection_id,
            name: &entry.canonical_name,
            snapshot: &entry.snapshot,
            ingress: entry.ingress_receipt,
        };
        self.hold(&draft, &entry.canonical_name, entry.sequence)
            .await;
        self.receipt(
            &draft,
            &entry.canonical_name,
            (entry.receipt_id, entry.sequence),
        )
        .await;
        self.seal(entry.attempt_id).await;
    }
}

fn stopped(stop: Option<Step>, done: Step) -> Result<(), Refusal> {
    if stop == Some(done) {
        Err(Refusal::Interrupted)
    } else {
        Ok(())
    }
}
