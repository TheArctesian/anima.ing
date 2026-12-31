//! The reads of an import from GitHub: one folder or one file of a repository that the hub
//! knows, through its GitHub App, each read fresh, never kept, and counted against the budget of
//! the request (K-E1 Section 13.1). A file whose name may hold a secret is never read, and a link
//! in the repository is never followed. No reply of GitHub reaches an error or a log (LOG-007).

use async_graphql::{Context, Error as GraphQlError, Result};
use provider_github::live::contents::{self as github, DirectoryRead, EntryKind, FileRead};
use source_exchange::{Problem, Request};

use super::model::{Skip, Source, SourceFile};
use super::{MOST_BYTES, MOST_FILE_BYTES, names, readers};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, invalid},
    engine::sources::{self, Keep, Reply},
    work::projects::{self, Readable},
};

/// The most files that one import reads from GitHub: with the listings, it stays inside the
/// budget of an API key (100 reads).
pub const MOST_REMOTE_FILES: usize = 40;

/// Where in the repository the hub reads.
pub(in crate::fleet::bots) struct Place<'a> {
    pub source: Source,
    /// `None`: the default branch.
    pub git_ref: Option<&'a str>,
    pub path: &'a str,
    /// The path names one file, not a folder.
    pub file: bool,
}

/// What the hub read: the files of the source, and each file that it did not read, with the
/// reason.
#[derive(Default)]
pub(in crate::fleet::bots) struct Gathered {
    pub files: Vec<SourceFile>,
    pub skipped: Vec<Skip>,
    bytes: usize,
}

fn unreachable() -> GraphQlError {
    coded(
        "GitHub could not be read now. Try again.",
        ErrorCode::Unavailable,
    )
}

fn missing() -> GraphQlError {
    coded(
        "The repository has no such file or folder.",
        ErrorCode::NotFound,
    )
}

/// One fresh read: the reply of a 200, `None` for a 404.
async fn ask(
    ctx: &Context<'_>,
    repository: &Readable,
    request: Result<Request, Problem>,
) -> Result<Option<Reply>> {
    let request =
        request.map_err(|_| invalid(&[FieldError::new("link", "Not a path the hub reads.")]))?;
    let scheduling = projects::live_read(ctx)?;
    let reply = sources::ask(&scheduling, repository.account, &request, Keep::never())
        .await
        .map_err(|_| unreachable())?;
    if reply.stale() {
        return Err(unreachable());
    }
    match reply.response().status {
        200 => Ok(Some(reply)),
        404 => Ok(None),
        _ => Err(unreachable()),
    }
}

/// The files of `place` that the reader of its source reads.
///
/// # Errors
/// `NOT_FOUND` when the path is not in the repository; `UNAVAILABLE` when GitHub cannot be read
/// or the request has asked it as often as it may; `VALIDATION` for a folder link to a file.
pub(in crate::fleet::bots) async fn gather(
    ctx: &Context<'_>,
    repository: &Readable,
    place: &Place<'_>,
) -> Result<Gathered> {
    let mut gathered = Gathered::default();
    if place.file {
        gathered
            .read(ctx, (repository, place.git_ref), place.path)
            .await?;
        return Ok(gathered);
    }
    let mut wanted = Vec::new();
    for (index, sub) in place.source.subfolders().iter().enumerate() {
        let parts = [place.path, sub];
        let folder = parts.iter().filter(|part| !part.is_empty()).copied();
        let folder = folder.collect::<Vec<_>>().join("/");
        let request = github::directory_request(&repository.name, &folder, place.git_ref);
        let Some(reply) = ask(ctx, repository, request).await? else {
            if index == 0 {
                return Err(missing());
            }
            continue;
        };
        let listing = github::directory_parse(&reply.response()).map_err(|_| unreachable())?;
        let DirectoryRead::Directory(directory) = listing else {
            return Err(invalid(&[FieldError::new(
                "link",
                "That path is a file: give a link with /blob/.",
            )]));
        };
        wanted.extend(
            (directory.entries.into_iter())
                .filter(|entry| entry.kind != EntryKind::Directory)
                .filter(|entry| readers::wants(place.source, &entry.path)),
        );
    }
    for entry in wanted {
        match entry.kind {
            EntryKind::File if entry.size > MOST_FILE_BYTES as u64 => {
                gathered.skip(&entry.path, "larger than 256 KiB");
            }
            EntryKind::File => {
                (gathered.read(ctx, (repository, place.git_ref), &entry.path)).await?;
            }
            _ => gathered.skip(&entry.path, "a link, which the hub does not follow"),
        }
    }
    Ok(gathered)
}

impl Gathered {
    fn skip(&mut self, path: &str, reason: &str) {
        self.skipped.push(Skip::new(path, reason));
    }

    /// Reads the file at `path` unless its name may hold a secret or a limit is reached.
    async fn read(
        &mut self,
        ctx: &Context<'_>,
        (repository, git_ref): (&Readable, Option<&str>),
        path: &str,
    ) -> Result<()> {
        if !names::is_relative_path(path) {
            return Ok(());
        }
        if names::may_hold_a_secret(path) {
            self.skip(path, "not read: may hold a secret");
            return Ok(());
        }
        if self.files.len() >= MOST_REMOTE_FILES {
            self.skip(
                path,
                "not read: one import reads at most 40 files from GitHub",
            );
            return Ok(());
        }
        let request = github::file_request(&repository.name, path, git_ref);
        let reply = ask(ctx, repository, request).await?.ok_or_else(missing)?;
        match github::file_parse(&reply.response()) {
            Ok(FileRead::Text { text, .. }) if text.len() > MOST_FILE_BYTES => {
                self.skip(path, "larger than 256 KiB");
            }
            Ok(FileRead::Text { text, .. }) if self.bytes + text.len() > MOST_BYTES => {
                self.skip(path, "not read: more than 900 KiB in all");
            }
            Ok(FileRead::Text { text, .. }) => {
                self.bytes += text.len();
                self.files.push(SourceFile {
                    path: path.to_owned(),
                    text,
                });
            }
            Ok(FileRead::TooLarge(_)) => self.skip(path, "larger than 256 KiB"),
            Ok(FileRead::Binary(_)) => self.skip(path, "not text"),
            Ok(FileRead::Symlink { .. }) => {
                self.skip(path, "a link, which the hub does not follow");
            }
            Ok(FileRead::Directory | FileRead::Submodule { .. }) => self.skip(path, "not a file"),
            Err(_) => return Err(unreachable()),
        }
        Ok(())
    }
}
