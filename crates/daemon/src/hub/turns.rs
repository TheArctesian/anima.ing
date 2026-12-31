//! Share the K8 ordinary-request turn across clients of one enrollment; the long requests (K10
//! polling, the reads of sessions and the requests for sign-ins, K8 Sections 13.2 and 14.3) stay
//! independent, and so do the calls of a lead, which have a bound of their own (K10 Section 6.5 E).

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, PoisonError, Weak},
};

use super::Call;

type Turn = tokio::sync::Mutex<()>;
static TURNS: Mutex<BTreeMap<[u8; 32], Weak<Turn>>> = Mutex::new(BTreeMap::new());

pub(super) fn for_call(call: &Call<'_>) -> Option<Arc<Turn>> {
    if matches!(
        call.route,
        "work/v1/commands" | "work/v1/thread-tools" | super::sessions::READS
    ) {
        return None;
    }
    #[cfg(unix)]
    if call.route == super::sign_ins::REQUESTS {
        return None;
    }
    let key = call.bearer?.hash().to_bytes();
    let mut turns = TURNS.lock().unwrap_or_else(PoisonError::into_inner);
    turns.retain(|_, turn| turn.strong_count() > 0);
    if let Some(turn) = turns.get(&key).and_then(Weak::upgrade) {
        return Some(turn);
    }
    let turn = Arc::new(Turn::new(()));
    turns.insert(key, Arc::downgrade(&turn));
    Some(turn)
}

#[cfg(test)]
mod tests;
