//! Operator receipts for exact, authenticated test-phone selection.

mod admission;
mod offers;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Caller, EndReason, EnrolledPhone, Error, LeaseBook, LeaseScope, Stage};
use crate::ids::DeviceId;

pub(crate) use admission::accept_enrollment_in;
pub(crate) use offers::{PhoneOffer, PhoneOffers, SelectionRequest};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Enrollment {
    pub id: Uuid,
    pub node: DeviceId,
    pub selection: Uuid,
}

impl Enrollment {
    fn valid(self) -> bool {
        !self.id.is_nil() && !self.selection.is_nil()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct EnrolledRequest {
    pub(super) request: Enrollment,
    result: Option<Result<EnrolledPhone, Error>>,
}

impl LeaseBook {
    pub(crate) fn enrolled_phones(&self, caller: &Caller) -> Result<Vec<EnrolledPhone>, Error> {
        operator(caller)?;
        let mut phones: Vec<_> = self
            .phones
            .iter()
            .filter(|((account, _), phone)| *account == caller.holder().account && !phone.disabled)
            .map(|(_, phone)| phone.enrolled)
            .collect();
        phones.sort_unstable_by_key(|phone| phone.reference);
        Ok(phones)
    }

    pub(crate) fn enrollment_receipt(
        &self,
        caller: &Caller,
        request: Enrollment,
    ) -> Result<Option<EnrolledPhone>, Error> {
        operator(caller)?;
        if !request.valid() {
            return Err(Error::Validation);
        }
        match self.enrollments.get(&(caller.holder().account, request.id)) {
            Some(receipt) if receipt.request == request => receipt.result.transpose(),
            Some(_) => Err(Error::Conflict),
            None => Ok(None),
        }
    }

    pub(crate) fn reserve_enrollment(
        &mut self,
        caller: &Caller,
        request: Enrollment,
    ) -> Result<(), Error> {
        let _ = self.enrollment_receipt(caller, request)?;
        self.enrollments
            .entry((caller.holder().account, request.id))
            .or_insert(EnrolledRequest {
                request,
                result: None,
            });
        Ok(())
    }

    pub(crate) fn enroll_selection(
        &mut self,
        caller: &Caller,
        (request, offer): (Enrollment, PhoneOffer),
        (eligible, now): (bool, DateTime<Utc>),
    ) -> Result<EnrolledPhone, Error> {
        if let Some(receipt) = self.enrollment_receipt(caller, request)? {
            return Ok(receipt);
        }
        let key = (caller.holder().account, request.id);
        if !offer.matches(caller, request, now) || !self.enrollments.contains_key(&key) {
            return Err(Error::NotFound);
        }
        let phone = EnrolledPhone {
            reference: offer.phone,
            platform: offer.platform,
            node: offer.node,
        };
        let result = if eligible {
            self.enroll_phone(caller, phone).map(|()| phone)
        } else {
            Err(Error::NotFound)
        };
        self.enrollments.insert(
            key,
            EnrolledRequest {
                request,
                result: Some(result),
            },
        );
        result
    }

    pub(crate) fn remove_enrolled_phone(
        &mut self,
        caller: &Caller,
        reference: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<LeaseScope>, Error> {
        operator(caller)?;
        let account = caller.holder().account;
        let phone = self
            .phones
            .get_mut(&(account, reference))
            .ok_or(Error::NotFound)?;
        phone.disabled = true;
        let mut affected: Vec<_> = self
            .leases
            .values()
            .filter(|row| row.holder.account == account && row.request.phone() == Some(reference))
            .map(|row| row.scope)
            .collect();
        affected.sort_unstable_by_key(|scope| scope.lease);
        let mut reclaim = Vec::new();
        for scope in affected {
            self.expire(scope.lease, now);
            if self.checked(account, scope)?.end.is_none() {
                self.stop(
                    scope.lease,
                    (now, EndReason::Released),
                    Some(caller.holder()),
                )?;
            }
            let row = self.checked(account, scope)?;
            if row.stage == Stage::Releasing && row.reclaim.is_none() {
                reclaim.push(scope);
            }
        }
        Ok(reclaim)
    }
}

fn operator(caller: &Caller) -> Result<(), Error> {
    caller.is_operator().then_some(()).ok_or(Error::Forbidden)
}
