//! The version of an entry is the tag of its main image (HOST-073, task H325). The main image is
//! the image of the service that `main` names, or of the service of `test` when `main` is
//! absent, in `compose.yaml` and in each GPU form.

use crate::entry::Entry;

/// The text without one leading `v` before a digit: `v1.2.3` is `1.2.3`.
pub(crate) fn bare(text: &str) -> &str {
    text.strip_prefix('v')
        .filter(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
        .unwrap_or(text)
}

/// The text of `tag` before and after the version when `tag` names `version`: the same text with
/// or without a leading `v`, alone or with a variant joined by `-` after it or before it
/// (`v1.2.3`, `1.2.3-cpu`, `slim-v1.2.3`). The version of HOST-067 moves only that part.
pub(crate) fn around<'a>(tag: &'a str, version: &str) -> Option<(&'a str, &'a str)> {
    let version = bare(version);
    if version.is_empty() {
        return None;
    }
    let lead = tag.len() - bare(tag).len();
    let rest = &tag[lead..];
    if rest == version || rest.starts_with(&format!("{version}-")) {
        return Some((&tag[..lead], &tag[lead + version.len()..]));
    }
    let ends = rest.ends_with(&format!("-{version}")) || rest.ends_with(&format!("-v{version}"));
    ends.then(|| (&tag[..tag.len() - version.len()], ""))
}

fn names(tag: &str, version: &str) -> bool {
    around(tag, version).is_some()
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
