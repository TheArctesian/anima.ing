//! Share the K8 ordinary-request turn across clients of one enrollment; K10 polling stays independent.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, PoisonError, Weak},
};

use super::Call;

type Turn = tokio::sync::Mutex<()>;
static TURNS: Mutex<BTreeMap<[u8; 32], Weak<Turn>>> = Mutex::new(BTreeMap::new());

pub(super) fn for_call(call: &Call<'_>) -> Option<Arc<Turn>> {
    if call.route == "work/v1/commands" {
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
