//! One live selection per authenticated node. Only the exact selector can ask it to recheck.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use chrono::{DateTime, Utc};
use tokio::sync::{oneshot, watch};
use uuid::Uuid;

use crate::{
    fleet::device_leases::{Caller, EnrolledPhone, Error, Platform},
    ids::{DeviceId, OperatorId},
};

use super::Enrollment;

const OFFER_LIMIT: usize = 128;

#[derive(Clone, Copy)]
pub(crate) struct PhoneOffer {
    pub account: OperatorId,
    pub node: DeviceId,
    pub selection: Uuid,
    pub phone: Uuid,
    pub platform: Platform,
    pub ends_at: DateTime<Utc>,
}

impl PhoneOffer {
    pub(in crate::fleet::device_leases) fn matches(
        self,
        caller: &Caller,
        request: Enrollment,
        now: DateTime<Utc>,
    ) -> bool {
        self.account == caller.holder().account
            && self.node == request.node
            && self.selection == request.selection
            && now < self.ends_at
    }
}

pub(crate) struct SelectionRequest {
    pub caller: Caller,
    pub request: Enrollment,
    pub answer: watch::Sender<Option<Result<EnrolledPhone, Error>>>,
}

type Response = watch::Receiver<Option<Result<EnrolledPhone, Error>>>;

struct ReadyOffer {
    offer: PhoneOffer,
    pending: Option<oneshot::Sender<SelectionRequest>>,
    waiting: Option<(Enrollment, Response)>,
}

impl ReadyOffer {
    fn live(&self) -> bool {
        self.pending.as_ref().is_some_and(|node| !node.is_closed())
            || self.waiting.as_ref().is_some_and(|(_, outcome)| {
                outcome.borrow().is_none() && outcome.has_changed().is_ok()
            })
    }
}

type Key = (OperatorId, DeviceId, Uuid);

#[derive(Clone, Default)]
pub(crate) struct PhoneOffers(Arc<Mutex<HashMap<Key, ReadyOffer>>>);

impl PhoneOffers {
    fn locked(&self) -> MutexGuard<'_, HashMap<Key, ReadyOffer>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn offer(
        &self,
        offer: PhoneOffer,
        now: DateTime<Utc>,
    ) -> Result<oneshot::Receiver<SelectionRequest>, Error> {
        if offer.selection.is_nil() || offer.phone.is_nil() || now >= offer.ends_at {
            return Err(Error::Validation);
        }
        let mut offers = self.locked();
        offers.retain(|_, entry| now < entry.offer.ends_at);
        let key = (offer.account, offer.node, offer.selection);
        let same_node = |(&(account, node, _), entry): (&Key, &ReadyOffer)| {
            account == offer.account && node == offer.node && entry.live()
        };
        if offers.len() >= OFFER_LIMIT || offers.contains_key(&key) || offers.iter().any(same_node)
        {
            return Err(Error::Conflict);
        }
        let (sender, receiver) = oneshot::channel();
        offers.insert(
            key,
            ReadyOffer {
                offer,
                pending: Some(sender),
                waiting: None,
            },
        );
        Ok(receiver)
    }

    pub(crate) fn request(
        &self,
        caller: Caller,
        request: Enrollment,
        now: DateTime<Utc>,
    ) -> Result<Response, Error> {
        let mut offers = self.locked();
        let exact = offers
            .get_mut(&(caller.holder().account, request.node, request.selection))
            .filter(|entry| entry.offer.matches(&caller, request, now))
            .ok_or(Error::NotFound)?;
        if let Some((previous, response)) = &exact.waiting {
            return if *previous == request {
                Ok(response.clone())
            } else {
                Err(Error::Conflict)
            };
        }
        let sender = exact.pending.take().ok_or(Error::NotFound)?;
        let (answer, response) = watch::channel(None);
        sender
            .send(SelectionRequest {
                caller,
                request,
                answer,
            })
            .map_err(|_| Error::NotFound)?;
        exact.waiting = Some((request, response.clone()));
        Ok(response)
    }

    pub(crate) fn admits(
        &self,
        caller: &Caller,
        request: Enrollment,
        now: DateTime<Utc>,
    ) -> Result<(), Error> {
        let offers = self.locked();
        let exact = offers
            .get(&(caller.holder().account, request.node, request.selection))
            .filter(|entry| entry.offer.matches(caller, request, now))
            .ok_or(Error::NotFound)?;
        if let Some((previous, _)) = &exact.waiting {
            return if *previous == request {
                Ok(())
            } else {
                Err(Error::Conflict)
            };
        }
        exact.live().then_some(()).ok_or(Error::NotFound)
    }
}
