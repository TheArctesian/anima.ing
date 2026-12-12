use std::{collections::BTreeMap, fmt::Write as _, sync::LazyLock};

use sha2::{Digest as _, Sha256};

use crate::{Recipe, entry::Entry};

static CURRENT: LazyLock<BTreeMap<String, String>> =
    LazyLock::new(|| crate::shipped().iter().filter_map(eligible).collect());

fn eligible(recipe: &Recipe) -> Option<(String, String)> {
    let metadata = recipe.entry.as_deref()?;
    let entry: Entry = serde_json::from_str(metadata).ok()?;
    if entry.anima.override_slots.is_empty()
        || !entry.tested_with_its_images()
        || !crate::check(recipe).is_empty()
    {
        return None;
    }
    let revision = recipe_revision([
        metadata,
        recipe.compose.as_deref()?,
        recipe.environment.as_deref()?,
    ]);
    Some((entry.id, revision))
}

/// Report whether a previously reviewed override still names an eligible shipped revision.
#[must_use]
pub fn is_current(id: &str, revision: &str) -> bool {
    CURRENT.get(id).is_some_and(|current| current == revision)
}

/// The immutable Hosting revision of the original entry, Compose and environment texts.
///
/// # Panics
///
/// Panics if the length of a text exceeds the digest format’s `u64` length field.
#[must_use]
pub fn recipe_revision(parts: [&str; 3]) -> String {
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
    let mut encoded = String::with_capacity(64);
    for byte in hash.finalize() {
        let _ = write!(encoded, "{byte:02x}");
    }
    encoded
}
