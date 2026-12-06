//! Lease-owned queue admission and unclaimed timeout.

use chrono::{DateTime, Utc};

use super::{
    Attention, AuditKind, EndReason, Error, LeaseBook, LeaseScope, Stage, View, Worker, event,
};
use crate::fleet::device_leases::{Holder, Request};
use crate::ids::{DeviceId, OperatorId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueueWork {
    Prepare {
        request: Request,
        node: Option<DeviceId>,
    },
    Reclaim {
        worker: Worker,
    },
}

impl LeaseBook {
    /// Read the exact holder who must still authorize device preparation.
    ///
    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` for a stale or ended scope.
    pub fn prepare_holder(
        &mut self,
        account: OperatorId,
        scope: LeaseScope,
        now: DateTime<Utc>,
    ) -> Result<Holder, Error> {
        self.live(account, scope, now).map(|row| row.holder.clone())
    }

    /// End the exact lease after the authenticated token store reports its holder is unusable.
    ///
    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` for a stale scope or prior end
    /// for a different reason.
    pub fn revoke_holder(
        &mut self,
        account: OperatorId,
        scope: LeaseScope,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        self.checked(account, scope)?;
        self.expire(scope.lease, now);
        match self.checked(account, scope)?.end {
            Some(end) if end.reason == EndReason::TokenRevoked => {}
            Some(_) => return Err(Error::Conflict),
            None => self.stop(scope.lease, (now, EndReason::TokenRevoked), None)?,
        }
        Ok(self.checked(account, scope)?.view(self.policy))
    }

    /// Derive K10 work from the authenticated lease and its recorded worker.
    ///
    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` if the lease generation or stage does
    /// not allow work.
    pub fn work_to_queue(
        &mut self,
        account: OperatorId,
        scope: LeaseScope,
        now: DateTime<Utc>,
    ) -> Result<QueueWork, Error> {
        self.checked(account, scope)?;
        self.expire(scope.lease, now);
        let row = self.checked(account, scope)?;
        match row.stage {
            Stage::Requested | Stage::Queued => {
                let node = row
                    .request
                    .phone()
                    .and_then(|reference| self.phones.get(&(account, reference)))
                    .map(|phone| phone.enrolled.node);
                Ok(QueueWork::Prepare {
                    request: row.request.clone(),
                    node,
                })
            }
            Stage::Releasing => row
                .prepare
                .map(|claim| QueueWork::Reclaim {
                    worker: claim.worker,
                })
                .ok_or(Error::Conflict),
            _ => Err(Error::Conflict),
        }
    }

    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` if the lease cannot enter the queue.
    pub fn queued(
        &mut self,
        account: OperatorId,
        scope: LeaseScope,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        let row = self.live(account, scope, now)?;
        if !matches!(row.stage, Stage::Requested | Stage::Queued) {
            return Err(Error::Conflict);
        }
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        row.stage = Stage::Queued;
        Ok(row.view(self.policy))
    }

    /// The K10 queue timed out before any worker claimed this item.
    ///
    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` when this unclaimed timeout does not
    /// match its state.
    #[expect(
        clippy::too_many_arguments,
        reason = "K10 supplies its account, lease scope, expired work type and server clock independently."
    )]
    pub fn queue_timed_out(
        &mut self,
        account: OperatorId,
        scope: LeaseScope,
        reclaim: bool,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        self.checked(account, scope)?;
        self.expire(scope.lease, now);
        let row = self.checked(account, scope)?;
        if !reclaim {
            return if row.end.is_some_and(|end| end.reason == EndReason::NoWorker) {
                Ok(row.view(self.policy))
            } else {
                Err(Error::Conflict)
            };
        }
        if row.reclaim.is_some() {
            return Err(Error::Conflict);
        }
        if row.stage == Stage::Ended && row.attention == Some(Attention::ReclaimFailed) {
            return Ok(row.view(self.policy));
        }
        if row.stage != Stage::Releasing {
            return Err(Error::Conflict);
        }
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        row.stage = Stage::Ended;
        row.attention = Some(Attention::ReclaimFailed);
        self.audit
            .push(event(row, None, AuditKind::Reclaimed { clean: false }, now));
        Ok(row.view(self.policy))
    }
}
