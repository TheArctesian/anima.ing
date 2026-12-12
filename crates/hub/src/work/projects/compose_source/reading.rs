//! The three reads of GitHub that a source needs: the head of a branch, how a newer commit
//! stands to the applied one, and the file at one commit. Each is read fresh and never kept.

use provider_github::live::{
    commits::{self, Ancestry},
    contents::{self as github, FileRead},
};
use source_exchange::{Body, Problem, Request};

use super::super::{code::address::is_commit, forge::Target};
use crate::engine::sources::{self, Keep, Reply, Scheduling};

/// Why a read gave nothing to apply. Fixed words: never a provider reply or a path (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unread {
    Unreachable,
    NotFound,
    NotText,
    Unusable,
}

impl Unread {
    pub(super) const fn words(self) -> &'static str {
        match self {
            Self::Unreachable => "GitHub could not be read now.",
            Self::NotFound => "The branch, the commit or the file is not in the repository.",
            Self::NotText => "The file is not a text file of at most 256 KiB.",
            Self::Unusable => "GitHub answered something the hub cannot use.",
        }
    }
}

/// A file whose name starts with `.env`. The environment file comes only from the operator: the hub
/// never reads one from a repository (R-760).
pub(super) fn is_environment_file(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .is_some_and(|name| name.to_ascii_lowercase().starts_with(".env"))
}

/// A commit as the hub stores it: 40 lower-case hexadecimal digits.
pub(super) fn commit(git_ref: &str) -> Option<String> {
    is_commit(git_ref).then(|| git_ref.to_ascii_lowercase())
}

async fn ask(
    s: &Scheduling,
    target: &Target,
    request: Result<Request, Problem>,
) -> Result<Reply, Unread> {
    let request = request.map_err(|_| Unread::Unusable)?;
    let reply = sources::ask(s, target.account, &request, Keep::never())
        .await
        .map_err(|_| Unread::Unreachable)?;
    if reply.stale() {
        return Err(Unread::Unreachable);
    }
    match reply.response().status {
        200 => Ok(reply),
        404 | 409 | 422 => Err(Unread::NotFound),
        _ => Err(Unread::Unreachable),
    }
}

/// The commit at the head of `branch` now.
pub(super) async fn head(s: &Scheduling, target: &Target, branch: &str) -> Result<String, Unread> {
    let reply = ask(s, target, commits::head_request(&target.name, branch)).await?;
    let found = commits::list_parse(&reply.response()).map_err(|_| Unread::Unusable)?;
    found
        .first()
        .and_then(|newest| commit(&newest.sha))
        .ok_or(Unread::NotFound)
}

/// How the commit `head` stands to the applied commit `base`.
pub(super) async fn ancestry(
    s: &Scheduling,
    target: &Target,
    (base, head): (&str, &str),
) -> Result<Ancestry, Unread> {
    let reply = ask(
        s,
        target,
        commits::compare_request(&target.name, base, head),
    )
    .await?;
    commits::compare_parse(&reply.response()).map_err(|_| Unread::Unusable)
}

pub(super) struct FetchedCompose {
    pub(super) text: String,
    pub(super) exact_path: bool,
}

/// The file at `at`, with independent full-path equality for applied provenance.
pub(super) async fn file_at(
    s: &Scheduling,
    target: &Target,
    (path, at): (&str, &str),
) -> Result<FetchedCompose, Unread> {
    if is_environment_file(path) {
        return Err(Unread::Unusable);
    }
    let reply = ask(
        s,
        target,
        github::file_request(&target.name, path, Some(at)),
    )
    .await?;
    let response = reply.response();
    if matches!(response.body, Body::TooLarge) {
        return Err(Unread::NotText);
    }
    match github::file_parse(&response).map_err(|_| Unread::Unusable)? {
        // GitHub answers a symbolic link to a file with that file: only the file asked for counts.
        FileRead::Text { file, .. }
            if is_environment_file(&file.path)
                || Some(file.name.as_str()) != path.rsplit('/').next() =>
        {
            Err(Unread::NotFound)
        }
        FileRead::Text { file, text } if text.len() <= compose_rules::LARGEST_FILE => {
            Ok(FetchedCompose {
                exact_path: file.path == path,
                text,
            })
        }
        FileRead::Directory | FileRead::Submodule { .. } | FileRead::Symlink { .. } => {
            Err(Unread::NotFound)
        }
        _ => Err(Unread::NotText),
    }
}
