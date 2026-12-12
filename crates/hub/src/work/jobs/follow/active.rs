use chrono::{DateTime, TimeDelta, Utc};
use std::time::Instant;
use uuid::Uuid;

use super::{ABSOLUTE, End, Enrollment, Holder, Now, Owner, Read, Receipt, cursor, ring::Ring};

const CLAIM: TimeDelta = TimeDelta::seconds(15);
const READER: TimeDelta = TimeDelta::seconds(20);

pub(super) struct Live {
    pub(super) receipt: Receipt,
    pub(super) owner: Owner,
    pub(super) generation: Uuid,
    pub(super) created: DateTime<Utc>,
    pub(super) created_mono: Instant,
    pub(super) reader_until: DateTime<Utc>,
    pub(super) reader_until_mono: Instant,
    pub(super) holder: Option<Holder>,
    pub(super) holder_until: Option<DateTime<Utc>>,
    pub(super) enrollment: Enrollment,
    pub(super) started: bool,
    pub(super) ring: Ring,
}

impl Live {
    pub(super) fn new(owner: Owner, receipt: Receipt, enrollment: Enrollment, now: Now) -> Self {
        Self {
            receipt,
            owner,
            enrollment,
            generation: Uuid::new_v4(),
            created: now.0,
            created_mono: now.1,
            reader_until: now.0 + READER,
            reader_until_mono: now.1 + READER.to_std().expect("positive reader lease"),
            holder: None,
            holder_until: None,
            started: false,
            ring: Ring::default(),
        }
    }
}
impl Live {
    pub(super) fn expired(&self, now: Now) -> Option<End> {
        if now.0 >= self.receipt.expires
            || now.0 >= self.reader_until
            || now.1 >= self.reader_until_mono
            || now.1.duration_since(self.created_mono) >= ABSOLUTE.to_std().expect("absolute lease")
        {
            return Some(End::Expired);
        }
        if self.holder_until.is_some_and(|until| now.0 >= until) {
            return Some(End::HolderLost);
        }
        if self.holder.is_none()
            && (now.0 - self.created >= CLAIM
                || now.1.duration_since(self.created_mono) >= CLAIM.to_std().expect("claim time"))
        {
            return Some(End::Unavailable);
        }
        None
    }

    pub(super) fn remaining(&self, now: Now, lease: DateTime<Utc>) -> u64 {
        let wall = self.receipt.expires.min(self.reader_until).min(lease) - now.0;
        let mono = self.reader_until_mono.saturating_duration_since(now.1);
        u64::try_from(wall.num_seconds())
            .unwrap_or_default()
            .min(mono.as_secs())
    }

    pub(super) fn refresh(&mut self, now: Now) {
        self.reader_until = self.receipt.expires.min(now.0 + READER);
        self.reader_until_mono = (self.created_mono + ABSOLUTE.to_std().expect("absolute lease"))
            .min(now.1 + READER.to_std().expect("positive reader lease"));
    }

    pub(super) fn page(&self, after: Option<&str>, cursors: &cursor::Cursors) -> Read {
        if !self.started {
            return if after.is_some() {
                Read::Invalid
            } else {
                Read::Pending
            };
        }
        let binding = self.binding();
        let next = match after {
            Some(token) => match cursors.open(&binding, token) {
                Some(next) => next,
                None => return Read::Invalid,
            },
            None => 1,
        };
        match self.ring.page(next) {
            Some(page) => {
                let cursor = cursors.make(&binding, page.next);
                Read::Page(page, cursor)
            }
            None => Read::Invalid,
        }
    }

    pub(super) fn binding(&self) -> cursor::Binding<'_> {
        cursor::Binding {
            receipt: &self.receipt,
            owner: self.owner,
            generation: self.generation,
            holder: self.holder.as_ref().expect("a started follow has a holder"),
        }
    }
}
