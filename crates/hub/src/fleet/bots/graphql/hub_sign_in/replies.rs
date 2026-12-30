//! The book of the open sign-ins of the hub (K12 Section 8.4): who opened each one, never a code.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, PoisonError},
};

use uuid::Uuid;

use crate::ids::TokenId;

/// Which credential opened each open sign-in, so a different session cannot reply to it.
#[derive(Clone, Default)]
pub struct Replies(Arc<Mutex<BTreeMap<Uuid, TokenId>>>);

impl Replies {
    pub(super) fn open(&self, session: Uuid, opener: TokenId) -> Lease {
        let mut book = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        book.insert(session, opener);
        Lease {
            book: self.clone(),
            session,
        }
    }

    pub(super) fn opened_by(&self, session: Uuid) -> Option<TokenId> {
        let book = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        book.get(&session).copied()
    }
}

/// The place of one sign-in in the book; it leaves the book with the subscription.
pub(super) struct Lease {
    book: Replies,
    session: Uuid,
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut book = self.book.0.lock().unwrap_or_else(PoisonError::into_inner);
        book.remove(&self.session);
    }
}
