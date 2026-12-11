//! The list "Who may ask" (THR-268): numeric GitHub account IDs only, as digits (K7). Pure.

use std::collections::BTreeSet;

use super::definition::Refusal;

/// The most accounts on one list.
pub const ASKERS_MAX: usize = 100;
/// The largest account ID: 2^53, the largest integer that a client reads exactly.
const ACCOUNT_MAX: i64 = 1 << 53;

const NOT_DIGITS: Refusal = Refusal {
    field: "accounts",
    message: "Give each account as its numeric GitHub ID, from 1 to 2^53.",
};
const TOO_MANY: Refusal = Refusal {
    field: "accounts",
    message: "Give at most 100 accounts.",
};

/// The account IDs of a new list, each once, in order. The text of an ID is never in a refusal.
///
/// # Errors
/// More than 100 accounts, or an ID that is not digits from 1 to 2^53.
pub fn parse(accounts: &[String]) -> Result<Vec<i64>, Refusal> {
    if accounts.len() > ASKERS_MAX {
        return Err(TOO_MANY);
    }
    let mut parsed = BTreeSet::new();
    for account in accounts {
        parsed.insert(account_id(account).ok_or(NOT_DIGITS)?);
    }
    Ok(parsed.into_iter().collect())
}

fn account_id(text: &str) -> Option<i64> {
    let digits = !text.is_empty() && text.len() <= 16 && text.bytes().all(|b| b.is_ascii_digit());
    digits
        .then(|| text.parse::<i64>().ok())
        .flatten()
        .filter(|id| (1..=ACCOUNT_MAX).contains(id))
}

/// The accounts that the new list adds and the accounts that it removes.
#[must_use]
pub fn difference(old: &[i64], new: &[i64]) -> (Vec<i64>, Vec<i64>) {
    let old: BTreeSet<i64> = old.iter().copied().collect();
    let new: BTreeSet<i64> = new.iter().copied().collect();
    (
        new.difference(&old).copied().collect(),
        old.difference(&new).copied().collect(),
    )
}
