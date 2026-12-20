//! The hold list, `holds.json`: each entry that the proposals keep at its version, with the
//! reason (HOST-067). The list is read strictly: a key that is not of its form, a hold that names
//! no entry, or a hold at a version that its entry does not have refuses the whole list, so that
//! a typing error never lifts a hold without a word.

use serde::{Deserialize, Serialize};

use crate::{Recipe, entry::Entry};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    holds: Vec<Hold>,
}

/// One entry that stays at `version` until a person removes the hold.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    pub entry: String,
    pub version: String,
    pub reason: String,
}

#[derive(Debug, thiserror::Error)]
pub enum HoldsError {
    #[error("the hold list is not of its form")]
    NotReadable(#[source] serde_json::Error),
    #[error("the hold of {0} names no entry of the catalogue")]
    NoEntry(String),
    #[error("the hold of {0} is not at the version of its entry")]
    NotAtVersion(String),
    #[error("the entry {0} has more than one hold")]
    Twice(String),
    #[error("the hold of {0} gives no reason")]
    NoReason(String),
}

fn version(recipes: &[Recipe], id: &str) -> Option<String> {
    let recipe = recipes.iter().find(|recipe| recipe.folder == id)?;
    let entry: Entry = serde_json::from_str(recipe.entry.as_deref()?).ok()?;
    Some(entry.version)
}

/// The holds of `text`, each of an entry of `recipes` at its version.
///
/// # Errors
/// [`HoldsError`] for the first hold that is not of its form or names no such entry.
pub fn holds(text: &str, recipes: &[Recipe]) -> Result<Vec<Hold>, HoldsError> {
    let list: List = serde_json::from_str(text).map_err(HoldsError::NotReadable)?;
    for (at, hold) in list.holds.iter().enumerate() {
        let name = || hold.entry.clone();
        if hold.reason.trim().is_empty() {
            return Err(HoldsError::NoReason(name()));
        }
        if list.holds[..at]
            .iter()
            .any(|other| other.entry == hold.entry)
        {
            return Err(HoldsError::Twice(name()));
        }
        match version(recipes, &hold.entry) {
            None => return Err(HoldsError::NoEntry(name())),
            Some(version) if version != hold.version => {
                return Err(HoldsError::NotAtVersion(name()));
            }
            Some(_) => {}
        }
    }
    Ok(list.holds)
}
