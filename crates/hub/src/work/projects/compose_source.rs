//! The Compose file of a managed application from a repository of a project (task H23,
//! HOST-039, R-214, R-NEW-h23source). The hub keeps where the file is and the commit it read,
//! never the file text. An apply always names the commit that was read and checked, never a
//! branch. The environment file comes only from the operator; the hub never reads one from the
//! repository. No path, file text or environment value reaches a log line, an error message,
//! the audit log or an event (LOG-007).

mod applying;
mod environment;
mod follow;
mod graphql;
mod model;
mod reading;
mod store;
#[cfg(test)]
mod tests;
mod verdict;

pub use self::follow::{FOLLOW_EVERY, Following, follow_sources};
pub(super) use self::graphql::{Mutation, Query};

/// Why a source was not checked or applied. Fixed words: never a path, a file or a value.
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Sealing(#[from] environment::Sealing),
    #[error("the apply could not be queued")]
    Queue(#[source] crate::work::jobs::Error),
}
