//! A lease's worker and attempt fence for the existing K10 queue.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::rules::event;
use super::{Attention, AuditKind, EndReason, Error, LeaseBook, LeaseScope, Stage, View};
use crate::ids::{DeviceId, JobId, OperatorId};

mod queue;
pub use queue::QueueWork;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Worker {
    pub account: OperatorId,
    pub node: DeviceId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub job: JobId,
    pub attempt: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub worker: Worker,
    pub attempt: Attempt,
}

impl Claim {
    fn replaces(self, previous: Self) -> bool {
        self.worker == previous.worker
            && self.attempt.job == previous.attempt.job
            && self.attempt.attempt > previous.attempt.attempt
    }

    fn valid(self) -> bool {
        self.attempt.attempt > 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Progress {
    Downloading,
    Reclaiming,
    Provisioning,
    Booting,
}

impl From<Progress> for Stage {
    fn from(progress: Progress) -> Self {
        match progress {
            Progress::Downloading => Self::Downloading,
            Progress::Reclaiming => Self::Reclaiming,
            Progress::Provisioning => Self::Provisioning,
            Progress::Booting => Self::Booting,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrepareOutcome {
    Ready,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReclaimOutcome {
    Clean,
    PhoneClean(daemon_core::wire::PhoneCleanupReceipt),
    Failed,
}

impl LeaseBook {
    /// # Errors
    /// Returns `NotFound` for an unowned lease, `Validation` for an invalid attempt, or `Conflict`
    /// for a stale or ineligible worker.
    pub fn bind_prepare(
        &mut self,
        scope: LeaseScope,
        claim: Claim,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        let account = claim.worker.account;
        let policy = self.policy;
        let row = self.live(account, scope, now)?;
        if !claim.valid() {
            return Err(Error::Validation);
        }
        if let Some(previous) = row.prepare {
            if previous == claim {
                return Ok(row.view(policy));
            }
            if row.stage == Stage::Ready || !claim.replaces(previous) {
                return Err(Error::Conflict);
            }
        }
        let first = row.prepare.is_none();
        let phone = row.request.phone();
        self.hold_phone(claim.worker, scope, phone)?;
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        row.prepare = Some(claim);
        row.stage = Stage::Provisioning;
        row.estimate_seconds = None;
        if first {
            row.granted_at = Some(now);
            row.renewed_at = Some(now);
            self.audit.push(event(row, None, AuditKind::Granted, now));
        }
        Ok(row.view(self.policy))
    }

    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` when the attempt is stale or has
    /// already finished.
    #[expect(
        clippy::too_many_arguments,
        reason = "The lease fence, actual claim, reported progress and server clock are independent."
    )]
    pub fn prepare_progress(
        &mut self,
        scope: LeaseScope,
        claim: Claim,
        (progress, estimate_seconds): (Progress, Option<u32>),
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        let row = self.live(claim.worker.account, scope, now)?;
        if row.prepare != Some(claim) || row.stage == Stage::Ready {
            return Err(Error::Conflict);
        }
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        row.stage = progress.into();
        row.estimate_seconds = estimate_seconds;
        Ok(row.view(self.policy))
    }

    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` when the attempt cannot finish this
    /// generation.
    #[expect(
        clippy::too_many_arguments,
        reason = "The lease fence, actual claim, reported outcome and server clock are independent."
    )]
    pub fn prepare_finished(
        &mut self,
        scope: LeaseScope,
        claim: Claim,
        outcome: PrepareOutcome,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        let row = self.live(claim.worker.account, scope, now)?;
        if row.prepare != Some(claim)
            || (row.stage == Stage::Ready && outcome == PrepareOutcome::Failed)
        {
            return Err(Error::Conflict);
        }
        match outcome {
            PrepareOutcome::Ready => {
                let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
                row.stage = Stage::Ready;
                row.estimate_seconds = None;
            }
            PrepareOutcome::Failed => {
                self.stop(scope.lease, (now, EndReason::PreparationFailed), None)?;
            }
        }
        Ok(self.checked(claim.worker.account, scope)?.view(self.policy))
    }

    /// # Errors
    /// Returns `NotFound` for an unowned lease, `Validation` for an invalid attempt, or `Conflict`
    /// for an ineligible worker.
    pub fn bind_reclaim(
        &mut self,
        scope: LeaseScope,
        claim: Claim,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        let account = claim.worker.account;
        self.checked(account, scope)?;
        self.expire(scope.lease, now);
        let row = self.checked(account, scope)?;
        if !claim.valid() {
            return Err(Error::Validation);
        }
        if row.stage != Stage::Releasing
            || row.prepare.map(|claimed| claimed.worker) != Some(claim.worker)
        {
            return Err(Error::Conflict);
        }
        if let Some(previous) = row.reclaim
            && previous != claim
            && !claim.replaces(previous)
        {
            return Err(Error::Conflict);
        }
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        row.reclaim = Some(claim);
        Ok(row.view(self.policy))
    }

    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` for a stale or finished reclaim
    /// attempt.
    pub fn reclaim_progress(
        &mut self,
        scope: LeaseScope,
        claim: Claim,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        let account = claim.worker.account;
        self.checked(account, scope)?;
        self.expire(scope.lease, now);
        let row = self.checked(account, scope)?;
        if row.stage != Stage::Releasing || row.reclaim != Some(claim) {
            return Err(Error::Conflict);
        }
        Ok(row.view(self.policy))
    }

    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` when this attempt cannot finish the
    /// reclaim.
    #[expect(
        clippy::too_many_arguments,
        reason = "The lease fence, actual claim, reported outcome and server clock are independent."
    )]
    pub fn reclaim_finished(
        &mut self,
        scope: LeaseScope,
        claim: Claim,
        outcome: ReclaimOutcome,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        let row = self.checked(claim.worker.account, scope)?;
        if row.reclaim != Some(claim) {
            return Err(Error::Conflict);
        }
        let phone = row.request.phone().is_some();
        let (clean, receipt) = match outcome {
            ReclaimOutcome::Clean => (!phone, None),
            ReclaimOutcome::PhoneClean(receipt) if phone && receipt.valid() => {
                (true, Some(receipt))
            }
            ReclaimOutcome::PhoneClean(_) => return Err(Error::Validation),
            ReclaimOutcome::Failed => (false, None),
        };
        if row.stage == Stage::Ended
            && row.phone_cleanup == receipt
            && row
                .attention
                .is_none_or(|attention| attention != Attention::ReclaimFailed)
                == clean
        {
            return Ok(row.view(self.policy));
        }
        if row.stage != Stage::Releasing {
            return Err(Error::Conflict);
        }
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        row.phone_cleanup = receipt;
        row.stage = Stage::Ended;
        row.attention = if clean {
            row.request
                .phone()
                .map(|_| Attention::WaitingForConfirmation)
        } else {
            Some(Attention::ReclaimFailed)
        };
        self.audit
            .push(event(row, None, AuditKind::Reclaimed { clean }, now));
        Ok(row.view(self.policy))
    }

    fn hold_phone(
        &mut self,
        worker: Worker,
        scope: LeaseScope,
        reference: Option<uuid::Uuid>,
    ) -> Result<(), Error> {
        let Some(reference) = reference else {
            return Ok(());
        };
        let phone = self
            .phones
            .get_mut(&(worker.account, reference))
            .filter(|phone| !phone.disabled && phone.enrolled.node == worker.node)
            .ok_or(Error::Conflict)?;
        if phone.held.is_some_and(|prior| prior != scope) {
            return Err(Error::Conflict);
        }
        phone.held = Some(scope);
        Ok(())
    }
}
