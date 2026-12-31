//! The version of an entry is the tag of its main image (HOST-073, task H325). The main image is
//! the image of the service that `main` names, or of the service of `test` when `main` is
//! absent, in `compose.yaml` and in each GPU form.

use crate::entry::Entry;

/// The text without one leading `v` before a digit: `v1.2.3` is `1.2.3`.
fn bare(text: &str) -> &str {
    text.strip_prefix('v')
        .filter(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
        .unwrap_or(text)
}

/// Whether `tag` names `version`: the same text with or without a leading `v`, alone or with a
/// variant joined by `-` after it or before it (`v1.2.3`, `1.2.3-cpu`, `slim-v1.2.3`).
fn names(tag: &str, version: &str) -> bool {
    let (tag, version) = (bare(tag), bare(version));
    !version.is_empty()
        && (tag == version
            || tag.starts_with(&format!("{version}-"))
            || tag.ends_with(&format!("-{version}"))
            || tag.ends_with(&format!("-v{version}")))
}

/// The tag of the image that the main service uses in `used` (the service and the image of each
/// service of one Compose file) names the version of the entry. A `main` that names no service
/// with a listed image fails; for the service of `test`, the test and the list of images already
/// have their own finding (`test_not_complete`, `image_not_listed`).
pub(crate) fn matched(entry: &Entry, used: &[(String, String)]) -> bool {
    let anima = &entry.anima;
    let main = anima.main.as_deref().unwrap_or(&anima.test.service);
    let pinned = (used.iter())
        .find(|(service, _)| service == main)
        .and_then(|(_, image)| {
            (anima.images.iter()).find(|pinned| pinned.service == main && pinned.image == *image)
        });
    match pinned {
        Some(pinned) => names(&pinned.tag, &entry.version),
        None => anima.main.is_none(),
    }
}
