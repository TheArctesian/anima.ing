//! Operator-only K10 follow state. Raw data never enters the job store.

mod active;
mod cursor;
mod registry;
pub(super) mod ring;
#[cfg(test)]
mod tests;

pub(crate) use registry::{
    Enrollment, EnrollmentCheck, EnrollmentResult, FollowAnswer, FollowRegistry,
};
pub(super) use registry::{ReceiptState, Scope, Started};

use std::{
    collections::{HashMap, VecDeque},
    sync::Mutex,
    time::Instant,
};

use active::Live;
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::{device_key::KeyId, wire::container_follow::Chunk};
use uuid::Uuid;

use crate::{
    ids::{DeviceId, OperatorId, TokenId},
    work::jobs::follow::cursor::Cursors,
};

const MAX_READERS: usize = 16;
const MAX_DEVICE_READERS: usize = 2;
const ABSOLUTE: TimeDelta = TimeDelta::seconds(900);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Owner {
    pub(super) operator: OperatorId,
    pub(super) token: TokenId,
    pub(super) parent: Option<TokenId>,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Holder {
    pub(super) device: DeviceId,
    pub(super) enrollment: Enrollment,
    pub(super) signer: KeyId,
    pub(super) attempt: u32,
}

pub(super) struct Receipt {
    pub(super) id: Uuid,
    pub(super) device: DeviceId,
    pub(super) container: String,
    pub(super) expires: DateTime<Utc>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    Stopped,
    Expired,
    HolderLost,
    TargetLost,
    SourceReset,
    Unavailable,
}

impl End {
    fn word(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Expired => "expired",
            Self::HolderLost => "holder_lost",
            Self::TargetLost => "target_lost",
            Self::SourceReset => "source_reset",
            Self::Unavailable => "unavailable",
        }
    }

    fn parse(word: &str) -> Self {
        match word {
            "stopped" => Self::Stopped,
            "expired" => Self::Expired,
            "holder_lost" => Self::HolderLost,
            "target_lost" => Self::TargetLost,
            "source_reset" => Self::SourceReset,
            _ => Self::Unavailable,
        }
    }
}

#[derive(Default)]
pub(super) struct Follows {
    active: Mutex<HashMap<Uuid, Live>>,
    endings: Mutex<VecDeque<(Uuid, End)>>,
    cursors: Cursors,
}

#[derive(Clone, Copy)]
pub(super) struct Now(pub(super) DateTime<Utc>, pub(super) Instant);

pub(super) enum Read {
    Invalid,
    Pending,
    Following,
    Ended(End),
    Page(ring::Page, String),
}

impl Follows {
    pub(super) fn reserve(
        &self,
        owner: Owner,
        receipt: Receipt,
        enrollment: Enrollment,
        now: Now,
    ) -> bool {
        let mut active = self.active.lock().expect("follow lock");
        if receipt.expires != now.0 + ABSOLUTE
            || active.len() >= MAX_READERS
            || active.contains_key(&receipt.id)
            || active
                .values()
                .filter(|entry| entry.receipt.device == receipt.device)
                .count()
                >= MAX_DEVICE_READERS
        {
            return false;
        }
        active.insert(receipt.id, Live::new(owner, receipt, enrollment, now));
        true
    }

    pub(super) fn claim(&self, id: Uuid, holder: Holder, now: Now) -> bool {
        let mut active = self.active.lock().expect("follow lock");
        let Some(item) = active.get_mut(&id) else {
            return false;
        };
        if holder.device != item.receipt.device
            || holder.attempt != 1
            || item.holder.is_some()
            || holder.enrollment != item.enrollment
            || item.expired(now).is_some()
        {
            return false;
        }
        item.holder = Some(holder);
        item.holder_until = Some(crate::clock::lease::end(now.0));
        true
    }

    pub(super) fn lease(&self, id: Uuid) -> Option<DateTime<Utc>> {
        self.active
            .lock()
            .expect("follow lock")
            .get(&id)
            .map(|item| item.reader_until.min(item.receipt.expires))
    }

    pub(super) fn owns_holder(&self, id: Uuid, holder: &Holder) -> bool {
        self.active
            .lock()
            .expect("follow lock")
            .get(&id)
            .and_then(|item| item.holder.as_ref())
            == Some(holder)
    }

    pub(super) fn enrollment(&self, id: Uuid) -> Option<Enrollment> {
        self.active
            .lock()
            .expect("follow lock")
            .get(&id)
            .map(|item| item.enrollment)
    }

    pub(super) fn end(&self, id: Uuid) {
        self.active.lock().expect("follow lock").remove(&id);
    }

    pub(super) fn ended(&self, id: Uuid) -> Option<End> {
        self.endings
            .lock()
            .expect("follow endings")
            .iter()
            .find_map(|(follow, reason)| (*follow == id).then_some(*reason))
    }

    fn remember(&self, id: Uuid, reason: End) {
        let mut endings = self.endings.lock().expect("follow endings");
        if endings.len() >= 2 * MAX_READERS {
            endings.pop_front();
        }
        endings.push_back((id, reason));
    }

    pub(super) fn live(&self, id: Uuid, time: impl FnOnce() -> Now) -> Option<Read> {
        let active = self.active.lock().expect("follow lock");
        active.get(&id).map(|item| match item.expired(time()) {
            Some(reason) => Read::Ended(reason),
            None if item.started => Read::Following,
            None => Read::Pending,
        })
    }

    pub(super) fn ingest(
        &self,
        id: Uuid,
        authority: &Holder,
        (chunk, fingerprint): (Chunk, [u8; 32]),
        (deadline, time): (DateTime<Utc>, impl FnOnce() -> Now),
    ) -> Result<(u64, u64), End> {
        let mut active = self.active.lock().expect("follow lock");
        let item = active.get_mut(&id).ok_or(End::Unavailable)?;
        if item.holder.as_ref() != Some(authority) {
            return Err(End::HolderLost);
        }
        let now = time();
        if let Some(reason) = item
            .expired(now)
            .or_else(|| (now.0 >= deadline).then_some(End::Expired))
        {
            self.remember(id, reason);
            active.remove(&id);
            return Err(reason);
        }
        let lease = crate::clock::lease::end(now.0).min(deadline);
        let remaining = item.remaining(now, lease);
        if remaining == 0 {
            self.remember(id, End::Expired);
            active.remove(&id);
            return Err(End::Expired);
        }
        let Some(next) = item.ring.ingest(chunk, fingerprint) else {
            self.remember(id, End::SourceReset);
            active.remove(&id);
            return Err(End::SourceReset);
        };
        item.started = true;
        item.holder_until = Some(lease);
        Ok((next, remaining))
    }

    pub(super) fn read(
        &self,
        (id, owner): (Uuid, Owner),
        after: Option<&str>,
        (deadline, time): (DateTime<Utc>, impl Fn() -> Now),
    ) -> Option<Read> {
        let mut active = self.active.lock().expect("follow lock");
        let item = active.get_mut(&id).filter(|item| item.owner == owner)?;
        let now = time();
        if let Some(reason) = item.expired(now) {
            self.remember(id, reason);
            active.remove(&id);
            return Some(Read::Ended(reason));
        }
        if now.0 >= deadline {
            return Some(Read::Invalid);
        }
        let result = match item.page(after, &self.cursors) {
            Read::Invalid => return Some(Read::Invalid),
            value => value,
        };
        let now = time();
        if let Some(reason) = item.expired(now) {
            self.remember(id, reason);
            active.remove(&id);
            return Some(Read::Ended(reason));
        }
        if now.0 >= deadline {
            return Some(Read::Invalid);
        }
        item.refresh(now);
        Some(result)
    }

    pub(super) fn stop(&self, (id, owner): (Uuid, Owner)) -> bool {
        let mut active = self.active.lock().expect("follow lock");
        if active.get(&id).is_some_and(|item| item.owner == owner) {
            active.remove(&id);
            return true;
        }
        false
    }

    pub(super) fn expire(&self, now: Now) -> Vec<(Uuid, End)> {
        let mut active = self.active.lock().expect("follow lock");
        let expired: Vec<_> = active
            .iter()
            .filter_map(|(id, entry)| entry.expired(now).map(|reason| (*id, reason)))
            .collect();
        for (id, reason) in &expired {
            self.remember(*id, *reason);
            active.remove(id);
        }
        expired
    }
}
