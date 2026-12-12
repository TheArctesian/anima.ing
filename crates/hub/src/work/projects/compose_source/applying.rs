//! The apply of a source at one commit that was read and checked: the source moves to the
//! commit once, then the apply is queued with the file text of that commit and the operator's
//! environment file; when the queue refuses it, the source moves back and the commit waits.

use sqlx::PgPool;

use super::{Error, environment, model::Source, reading::FetchedCompose, store};
use crate::{
    clock::Clock,
    fleet::{
        credentials::{Secret, Vault},
        events::Bus,
    },
    work::jobs::{self, ApplicationFiles, Job, Queue, repository_source::RepositoryApply},
};

/// Who asks for the apply.
pub(super) enum By {
    /// A signed-in operator, at `applyPendingSource`.
    Operator(jobs::Asker),
    /// The poller, for a source that follows its branch by itself (AUTO).
    Hub,
}

/// What an apply needs of the hub.
#[derive(Clone, Copy)]
pub(super) struct Parts<'a> {
    pub db: &'a PgPool,
    pub bus: &'a Bus,
    pub vault: &'a Vault,
    pub clock: &'a dyn Clock,
}

/// The operator's environment file of `source`, opened; `None` when it has none.
pub(super) fn opened(vault: &Vault, source: &Source) -> Result<Option<Secret>, Error> {
    source
        .environment
        .as_deref()
        .map(|sealed| environment::open(vault, (source.application, source.device), sealed))
        .transpose()
        .map_err(Error::from)
}

/// Queues the apply of `source` at `commit`, whose file is `text`; `None` when another check
/// or the operator moved the source first.
///
/// # Errors
/// [`Error::Queue`] when the queue refused the apply (the source is back at its commit, and
/// `commit` waits); a database or sealing failure otherwise.
/// Whether the application of `source` is still installed on its machine. A removal that ended
/// well ends its source too: the source is forgotten, so nothing installs it again by itself.
pub(super) async fn installed(db: &PgPool, source: &Source) -> Result<bool, Error> {
    let bound = jobs::application_bound(db, source.application, source.device)
        .await
        .map_err(Error::Queue)?;
    if !bound {
        store::forget(db, source.application).await?;
    }
    Ok(bound)
}

pub(super) async fn at_commit(
    parts: Parts<'_>,
    source: &Source,
    (commit, fetched): (&str, FetchedCompose),
    by: By,
) -> Result<Option<Job>, Error> {
    let now = parts.clock.now();
    let variables: Vec<String> = compose_rules::referenced(&fetched.text)
        .into_iter()
        .collect();
    let provenance = provenance(source, commit, fetched.exact_path);
    let files = ApplicationFiles {
        compose: Secret::from(fetched.text),
        environment: opened(parts.vault, source)?,
    };
    if !store::advance(
        parts.db,
        source,
        (commit, &variables),
        (now, matches!(by, By::Hub)),
    )
    .await?
    {
        return Ok(None);
    }
    let queue = Queue {
        db: parts.db,
        bus: parts.bus,
    };
    let target = (source.application, source.device, source.pull, source.keep);
    let asker = match by {
        By::Operator(asker) => Some(asker),
        By::Hub => None,
    };
    let queued = jobs::enqueue_repository_apply(
        (queue, parts.vault),
        target,
        (files, provenance),
        (asker, now),
    )
    .await;
    match queued {
        Ok(job) => Ok(Some(job)),
        Err(error) => {
            let words = match error {
                jobs::Error::Invalid(_) => "The machine refused the apply of this commit.",
                _ => "The apply of this commit could not be queued.",
            };
            store::restore(parts.db, source, (commit, words)).await?;
            Err(Error::Queue(error))
        }
    }
}

pub(super) fn provenance<'a>(
    source: &'a Source,
    commit: &'a str,
    exact_path: bool,
) -> Option<RepositoryApply<'a>> {
    exact_path.then_some(RepositoryApply {
        repository: source.repository,
        path: &source.path,
        commit,
    })
}
