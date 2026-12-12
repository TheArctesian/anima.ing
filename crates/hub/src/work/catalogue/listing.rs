//! The entries that the hub lists: each recipe that passes the static test of task H36.

use catalogue::{Recipe, check, entry::Entry};
use sha2::{Digest as _, Sha256};

use super::model::Listed;

/// The name of each variable of an example environment file, never a value.
fn variable_names(example: &str) -> Vec<String> {
    example
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(name, _)| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

fn listed_one(recipe: Recipe) -> Option<Listed> {
    if !check(&recipe).is_empty() {
        return None;
    }
    let metadata = recipe.entry.as_deref()?;
    let entry: Entry = serde_json::from_str(metadata).ok()?;
    let compose = recipe.compose?;
    let environment = recipe.environment?;
    Some(Listed {
        entry,
        revision: revision([metadata, &compose, &environment]),
        compose,
        variables: variable_names(&environment),
        environment,
    })
}

fn revision(parts: [&str; 3]) -> String {
    let mut hash = Sha256::new();
    hash.update(b"anima-catalogue-revision-v1\0");
    for part in parts {
        hash.update(
            u64::try_from(part.len())
                .expect("recipe length fits u64")
                .to_be_bytes(),
        );
        hash.update(part.as_bytes());
    }
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(64);
    for byte in hash.finalize() {
        let _ = write!(encoded, "{byte:02x}");
    }
    encoded
}

/// A recipe with a finding is not listed (HOST-047).
pub(super) fn listed(recipes: Vec<Recipe>) -> Vec<Listed> {
    let mut found: Vec<Listed> = recipes.into_iter().filter_map(listed_one).collect();
    found.sort_by(|left, right| left.entry.id.cmp(&right.entry.id));
    found
}
