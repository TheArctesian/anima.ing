use chrono::{DateTime, Utc};
use daemon_core::wire::PhoneCleanupReceipt;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::rules::event;
use super::{Attention, AuditKind, Caller, Error, LeaseBook, LeaseScope, Platform, Stage, View};
use crate::ids::{DeviceId, OperatorId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrolledPhone {
    pub reference: Uuid,
    pub platform: Platform,
    pub node: DeviceId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Phone {
    pub(super) enrolled: EnrolledPhone,
    pub(super) held: Option<LeaseScope>,
    #[serde(default)]
    pub(super) disabled: bool,
}

impl LeaseBook {
    /// # Errors
    /// Returns `Forbidden` for a non-operator, `Validation` for an invalid reference, or `Conflict`
    /// if the reference has a different enrollment.
    pub fn enroll_phone(&mut self, caller: &Caller, enrolled: EnrolledPhone) -> Result<(), Error> {
        if !caller.is_operator() {
            return Err(Error::Forbidden);
        }
        if enrolled.reference.is_nil() {
            return Err(Error::Validation);
        }
        let key = (caller.holder().account, enrolled.reference);
        if let Some(previous) = self.phones.get_mut(&key) {
            if previous.enrolled != enrolled || previous.disabled && previous.held.is_some() {
                return Err(Error::Conflict);
            }
            previous.disabled = false;
            return Ok(());
        }
        self.phones.insert(
            key,
            Phone {
                enrolled,
                held: None,
                disabled: false,
            },
        );
        Ok(())
    }

    pub(super) fn enrolled(
        &self,
        account: OperatorId,
        reference: Uuid,
        platform: Platform,
    ) -> bool {
        self.phones
            .get(&(account, reference))
            .is_some_and(|phone| !phone.disabled && phone.enrolled.platform == platform)
    }

    /// # Errors
    /// Refuses non-operators and foreign leases. An incomplete reclaim has no receipt.
    pub fn phone_cleanup_receipt(
        &self,
        caller: &Caller,
        scope: LeaseScope,
    ) -> Result<Option<&PhoneCleanupReceipt>, Error> {
        if !caller.is_operator() {
            return Err(Error::Forbidden);
        }
        Ok(self
            .checked(caller.holder().account, scope)?
            .phone_cleanup
            .as_ref())
    }

    /// # Errors
    /// Returns `Forbidden` for a non-operator, `NotFound` for an unowned lease, or `Conflict` when
    /// this phone has no clean reclaim awaiting confirmation.
    pub fn confirm_phone_cleanup(
        &mut self,
        caller: &Caller,
        (scope, receipt): (LeaseScope, Uuid),
        now: DateTime<Utc>,
    ) -> Result<View, Error> {
        if self
            .phone_cleanup_receipt(caller, scope)?
            .is_none_or(|found| found.id != receipt)
        {
            return Err(Error::Conflict);
        }
        let account = caller.holder().account;
        let row = self.checked(account, scope)?;
        if row.stage == Stage::Ended && row.attention.is_none() {
            return Ok(row.view(self.policy));
        }
        let reference = row.request.phone().ok_or(Error::Conflict)?;
        let phone_key = (account, reference);
        let phone = self.phones.get(&phone_key).ok_or(Error::Conflict)?;
        if row.stage != Stage::Ended
            || row.attention != Some(Attention::WaitingForConfirmation)
            || phone.held != Some(scope)
        {
            return Err(Error::Conflict);
        }
        let phone = self.phones.get_mut(&phone_key).ok_or(Error::Conflict)?;
        phone.held = None;
        let row = self.leases.get_mut(&scope.lease).ok_or(Error::NotFound)?;
        row.attention = None;
        self.audit.push(event(
            row,
            Some(caller.holder()),
            AuditKind::PhoneCleanupConfirmed,
            now,
        ));
        Ok(row.view(self.policy))
    }
}
