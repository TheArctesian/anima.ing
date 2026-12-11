//! A link to a file or a folder of a repository on GitHub, parsed strictly:
//! `https://github.com/<owner>/<repo>/blob|tree/<ref>/<path>` (K1 `BotImportInput.link`). The hub
//! never fetches the address itself: it finds the repository among those that its GitHub App
//! reads, and reads the path through the App. Pure.

/// The most characters of a link.
const MOST: usize = 2048;
const PREFIX: &str = "https://github.com/";

/// A file (`blob`) or a folder (`tree`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
}

/// What a link names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// `owner/name`.
    pub repository: String,
    pub kind: Kind,
    /// One segment: a branch, a tag or a commit. A branch with a `/` in its name cannot be told
    /// from its path, so its first segment is taken as the ref.
    pub git_ref: String,
    /// From the root of the repository; empty for the root of a `tree`.
    pub path: String,
}

fn is_owner(text: &str) -> bool {
    (1..=39).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn is_segment(text: &str) -> bool {
    (1..=255).contains(&text.len())
        && !matches!(text, "." | "..")
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+@~=,".contains(&b))
}

/// The repository, the ref and the path of `text`; `None` for any other address: another host,
/// a query, a fragment, an escaped byte, a `..` or a part that GitHub does not use.
#[must_use]
pub fn parse(text: &str) -> Option<Link> {
    if text.len() > MOST {
        return None;
    }
    let rest = text.strip_prefix(PREFIX)?;
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let parts: Vec<&str> = rest.split('/').collect();
    let [owner, repository, kind, git_ref, path @ ..] = parts.as_slice() else {
        return None;
    };
    let kind = match *kind {
        "blob" => Kind::File,
        "tree" => Kind::Folder,
        _ => return None,
    };
    let fits = is_owner(owner)
        && is_segment(repository)
        && is_segment(git_ref)
        && path.iter().all(|segment| is_segment(segment))
        && (kind == Kind::Folder || !path.is_empty());
    fits.then(|| Link {
        repository: format!("{owner}/{repository}"),
        kind,
        git_ref: (*git_ref).to_owned(),
        path: path.join("/"),
    })
}
