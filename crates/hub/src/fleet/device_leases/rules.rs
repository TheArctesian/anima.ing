//! Lease eligibility is evaluated at the hub's clock before every action.

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use super::{
    Attention, Audit, AuditKind, Caller, End, EndReason, Error, Holder, Lease, LeaseBook,
    LeaseScope, ListedLease, Policy, Stage, View,
};
use crate::ids::OperatorId;

const QUEUE_WAIT: TimeDelta = TimeDelta::minutes(10);

impl LeaseBook {
    /// # Errors
    /// Returns `NotFound` when this caller cannot see the lease.
    pub fn inspect(
        &mut self,
        caller: &Caller,
        id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        let row = self
            .leases
            .get(&id)
            .filter(|row| caller.sees(&row.holder, true))
            .ok_or(Error::NotFound)?;
        let scope = row.scope;
        self.expire(id, now);
        Ok(self
            .checked(caller.holder().account, scope)?
            .view(self.policy))
    }

    pub fn list(&mut self, caller: &Caller, now: DateTime<Utc>) -> Vec<ListedLease> {
        let visible: Vec<_> = self
            .leases
            .values()
            .filter(|row| caller.sees(&row.holder, true))
            .map(|row| row.scope.lease)
            .collect();
        let mut result = Vec::new();
        for id in visible {
            self.expire(id, now);
            if let Some(row) = self.leases.get(&id) {
                result.push(ListedLease {
                    view: row.view(self.policy),
                    holder: caller.is_operator().then(|| row.holder.clone()),
                    held_by_caller: caller.holder().token == row.holder.token,
                });
            }
        }
        result.sort_unstable_by_key(|row| row.view.scope.lease);
        result
    }

    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` for an old generation, a lapse, or a
    /// lease without a grant.
    pub fn renew(
        &mut self,
        caller: &Caller,
        scope: LeaseScope,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        self.authorize(caller, scope, false)?;
        self.live(caller.holder().account, scope, now)?;
        let policy = self.policy;
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        let previous = row.renewed_at.ok_or(Error::Conflict)?;
        if now > previous {
            row.renewed_at = Some(now);
            row.renewals = row.renewals.saturating_add(1);
        }
        Ok(row.view(policy))
    }

    /// The shared gate for screen-ticket creation, upgrade and device input.
    ///
    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` for a lease that is no longer ready.
    pub fn ready(
        &mut self,
        caller: &Caller,
        scope: LeaseScope,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        self.authorize(caller, scope, true)?;
        let policy = self.policy;
        let row = self.live(caller.holder().account, scope, now)?;
        if row.stage != Stage::Ready {
            return Err(Error::Conflict);
        }
        Ok(row.view(policy))
    }

    /// # Errors
    /// Returns `NotFound` for an unowned lease or `Conflict` for a different generation or an
    /// already ended lease without a release receipt.
    pub fn release(
        &mut self,
        caller: &Caller,
        scope: LeaseScope,
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        self.authorize(caller, scope, true)?;
        if let Some(receipt) = self
            .checked(caller.holder().account, scope)?
            .release_receipt
        {
            return Ok(receipt);
        }
        self.live(caller.holder().account, scope, now)?;
        self.stop(
            scope.lease,
            (now, EndReason::Released),
            Some(caller.holder()),
        )?;
        let policy = self.policy;
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        let receipt = row.view(policy);
        row.release_receipt = Some(receipt);
        Ok(receipt)
    }

    /// Run without a subscriber. Returned releasing rows identify reclaim work for the queue.
    pub fn sweep(&mut self, now: DateTime<Utc>) -> Vec<View> {
        let mut ids: Vec<_> = self.leases.keys().copied().collect();
        ids.sort_unstable();
        ids.into_iter()
            .filter_map(|id| {
                self.expire(id, now);
                self.leases
                    .get(&id)
                    .filter(|row| row.stage == Stage::Releasing)
                    .map(|row| row.view(self.policy))
            })
            .collect()
    }

    pub(super) fn sweep_work(&self) -> (Option<DateTime<Utc>>, bool) {
        let next = self
            .leases
            .values()
            .filter(|row| row.end.is_none())
            .filter_map(|row| deadline(row, self.policy))
            .map(|(time, _)| time)
            .min();
        let reclaim = self
            .leases
            .values()
            .any(|row| row.stage == Stage::Releasing && row.reclaim.is_none());
        (next, reclaim)
    }

    pub fn use_policy(&mut self, policy: Policy, now: DateTime<Utc>) {
        self.sweep(now);
        self.policy = policy;
        self.sweep(now);
    }

    fn authorize(
        &self,
        caller: &Caller,
        scope: LeaseScope,
        account_view: bool,
    ) -> Result<(), Error> {
        let lease = self
            .leases
            .get(&scope.lease)
            .filter(|row| caller.sees(&row.holder, account_view))
            .ok_or(Error::NotFound)?;
        if lease.scope != scope {
            return Err(Error::Conflict);
        }
        Ok(())
    }

    pub(super) fn checked(&self, account: OperatorId, scope: LeaseScope) -> Result<&Lease, Error> {
        let row = self
            .leases
            .get(&scope.lease)
            .filter(|row| row.holder.account == account)
            .ok_or(Error::NotFound)?;
        if row.scope != scope {
            return Err(Error::Conflict);
        }
        Ok(row)
    }

    pub(super) fn live(
        &mut self,
        account: OperatorId,
        scope: LeaseScope,
        now: DateTime<Utc>,
    ) -> Result<&Lease, Error> {
        self.checked(account, scope)?;
        self.expire(scope.lease, now);
        let row = self.checked(account, scope)?;
        if row.end.is_some() {
            return Err(Error::Conflict);
        }
        Ok(row)
    }

    pub(super) fn expire(&mut self, id: Uuid, now: DateTime<Utc>) {
        let Some(row) = self.leases.get(&id).filter(|row| row.end.is_none()) else {
            return;
        };
        if let Some((at, reason)) = deadline(row, self.policy).filter(|(at, _)| now >= *at) {
            let _ = self.stop(id, (at, reason), None);
        }
    }

    pub(super) fn stop(
        &mut self,
        id: Uuid,
        (now, reason): (DateTime<Utc>, EndReason),
        actor: Option<&Holder>,
    ) -> Result<(), Error> {
        let row = self.leases.get_mut(&id).ok_or(Error::NotFound)?;
        if row.end.is_some() {
            return Err(Error::Conflict);
        }
        let end = End {
            at: now,
            reason,
            renewals: row.renewals,
        };
        row.end = Some(end);
        row.stage = if row.prepare.is_some() {
            Stage::Releasing
        } else {
            Stage::Ended
        };
        row.estimate_seconds = None;
        row.attention = match reason {
            EndReason::NoWorker => Some(Attention::NoWorker),
            EndReason::PreparationFailed => Some(Attention::PreparationFailed),
            _ => None,
        };
        self.audit
            .push(event(row, actor, AuditKind::Ended(end), now));
        Ok(())
    }
}

fn deadline(row: &Lease, policy: Policy) -> Option<(DateTime<Utc>, EndReason)> {
    row.deadline(policy).or_else(|| {
        row.requested_at
            .checked_add_signed(QUEUE_WAIT)
            .map(|time| (time, EndReason::NoWorker))
    })
}

pub(super) fn event(
    row: &Lease,
    actor: Option<&Holder>,
    kind: AuditKind,
    at: DateTime<Utc>,
) -> Audit {
    Audit {
        scope: row.scope,
        holder: row.holder.clone(),
        actor: actor.cloned(),
        kind,
        at,
    }
}
