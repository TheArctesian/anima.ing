use std::{collections::BTreeMap, fmt::Write as _, sync::LazyLock};

use sha2::{Digest as _, Sha256};

use crate::{Recipe, entry::Entry, gpu::GpuForm};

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
    let revision = recipe_revision(
        [
            metadata,
            recipe.compose.as_deref()?,
            recipe.environment.as_deref()?,
        ],
        &recipe.gpu_forms,
    );
    Some((entry.id, revision))
}

/// Report whether a previously reviewed override still names an eligible shipped revision.
#[must_use]
pub fn is_current(id: &str, revision: &str) -> bool {
    CURRENT.get(id).is_some_and(|current| current == revision)
}

/// The immutable Hosting revision of the original entry, Compose and environment texts.
/// Append each GPU file name and text in backend order. Preserve v1 for CPU-only recipes.
///
/// # Panics
///
/// Panics if the length of a text exceeds the digest format’s `u64` length field.
#[must_use]
pub fn recipe_revision(parts: [&str; 3], forms: &[GpuForm]) -> String {
    let mut hash = Sha256::new();
    hash.update(b"anima-catalogue-revision-v1\0");
    let mut ordered: Vec<_> = forms.iter().collect();
    ordered.sort_by_key(|form| form.backend);
    let files = ordered
        .into_iter()
        .flat_map(|form| [form.backend.file(), form.compose.as_str()]);
    for part in parts.into_iter().chain(files) {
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

#[test]
fn h305_revision_binds_gpu_names_and_contents_without_changing_plain_recipes() {
    use crate::gpu::Backend;
    let revision = |forms: &[GpuForm]| recipe_revision(["entry", "compose", "example"], forms);
    assert_eq!(
        revision(&[]),
        "30e230db6db43e90a6f1918f775efa1910c1830b201aad14cb9bdc046c6d6416"
    );
    let cuda = GpuForm {
        backend: Backend::Cuda,
        compose: "original".into(),
    };
    let rocm = GpuForm {
        backend: Backend::Rocm,
        ..cuda.clone()
    };
    let changed = GpuForm {
        compose: "changed".into(),
        ..cuda.clone()
    };
    let single = revision(std::slice::from_ref(&cuda));
    assert_ne!(single, revision(&[]));
    assert_ne!(single, revision(std::slice::from_ref(&rocm)));
    assert_ne!(single, revision(std::slice::from_ref(&changed)));
    let both = revision(&[cuda.clone(), rocm.clone()]);
    assert_ne!(single, both);
    assert_eq!(both, revision(&[rocm, cuda]));
}
