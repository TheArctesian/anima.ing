//! Workstreams: one purpose that stays over many threads (WKS-001 to WKS-057 of
//! docs/proposals/workstreams.md).
//!
//! This domain keeps the record of a workstream and serves its K1 roots (task WK3): the brief, the
//! projects, the level, the branches of a merge, the pieces and the decisions. The person changes it,
//! and a run of the lead proposes (WK4). The hub wakes the lead for a new fact, and the lead starts agents
//! for accepted pieces (WK5). The person stops all of them at one time (WK9). Nothing is merged yet (WK10 and WK11).
//!
//! [`pieces`] gives the state of a piece of work from facts, never from the words of an agent
//! (WKS-006), and [`facts`] reads those facts. [`merging`] says whether the hub may merge the pull
//! request of a piece with no person (WKS-035). [`lead`] answers the calls that a run of the lead
//! makes, and refuses the ones that the workstream does not permit (WKS-014, WKS-015). Each change writes its audit entry in its own
//! transaction ([`trail`]). No error, no entry and no log holds a text of the person or of the
//! lead (LOG-007).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

mod changes;
pub mod definition;
pub mod facts;
pub mod graphql;
pub mod lead;
mod links;
pub mod merging;
pub mod model;
pub mod pieces;
mod store;
#[cfg(test)]
mod tests;
pub mod trail;

pub use self::changes::{
    Added, Answer, Stopped, add_piece, change, decide_piece, decide_question, delete, make, order,
    set_state, stop,
};
pub use self::links::link;

use async_graphql::Enum;
use sqlx::PgPool;

use self::model::{Definition, Piece, Workstream};
use crate::{
    api_errors::FieldError,
    fleet::{bots, events},
    ids::{WorkstreamId, WorkstreamPieceId},
    work::projects,
};

const FOREIGN_REPOSITORY: &str = "The repository is not in a project of the workstream.";

/// Why an operation on a workstream failed. Fixed words: never a value of the input (LOG-007).
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no workstream has this ID")]
    NotFound,
    #[error("no piece has this ID")]
    NoPiece,
    #[error("no decision has this ID")]
    NoDecision,
    #[error("no project has one of these IDs")]
    NoProject,
    #[error("no repository has this ID")]
    NoRepository,
    #[error("no bot has this ID")]
    NoBot,
    #[error("no thread has this ID")]
    NoThread,
    #[error("some input is not valid")]
    Invalid(Vec<FieldError>),
    #[error("it changed since this revision")]
    Stale,
    #[error("this request made a piece of a different workstream")]
    RequestTaken,
    #[error("a thread of the workstream works")]
    ThreadWorks,
    #[error("the pull request belongs to a different piece")]
    PullRequestTaken,
    #[error("a stored workstream cannot be read")]
    Unreadable,
    #[error("the lead could not be read")]
    Lead(#[source] bots::Error),
    #[error("the audit entry could not be written")]
    Audit(#[source] events::Error),
    #[error("the answer to the lead could not be encoded")]
    Encoding(#[from] serde_json::Error),
    #[error("database error")]
    Database(#[from] sqlx::Error),
}

impl Error {
    fn invalid(field: &'static str, message: &'static str) -> Self {
        Self::Invalid(vec![FieldError::new(field, message)])
    }
}

/// Checks what a definition names, outside a transaction: its projects, the projects of the
/// repositories of its merges and its lead (WKS-001, WKS-034).
///
/// # Errors
/// `NoProject`, `NoRepository` or `NoBot`; `Invalid` for a repository of a different project.
pub async fn verify(db: &PgPool, definition: &Definition) -> Result<(), Error> {
    for project in &definition.projects {
        if !projects::project_exists(db, *project).await? {
            return Err(Error::NoProject);
        }
    }
    for merge in &definition.merges {
        let project = projects::project_of_repository(db, merge.repository).await?;
        let project = project.ok_or(Error::NoRepository)?;
        if !definition.projects.contains(&project) {
            return Err(Error::invalid("merges.repositoryId", FOREIGN_REPOSITORY));
        }
    }
    if let Some(lead) = definition.lead {
        let lead = bots::get(db, lead).await.map_err(Error::Lead)?;
        lead.ok_or(Error::NoBot)?;
    }
    Ok(())
}

/// Each workstream, the newest change first.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn list(db: &PgPool) -> Result<Vec<Workstream>, Error> {
    store::list(&mut *db.acquire().await?).await
}

/// One workstream; `None` when none has this ID.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn get(db: &PgPool, id: WorkstreamId) -> Result<Option<Workstream>, Error> {
    store::get(&mut *db.acquire().await?, id).await
}

/// The piece `id`, with the workstream that holds it.
///
/// # Errors
/// `NoPiece`, `Database` or `Unreadable`.
pub async fn piece(db: &PgPool, id: WorkstreamPieceId) -> Result<(Workstream, Piece), Error> {
    let mut conn = db.acquire().await?;
    let of = store::workstream_of_piece(&mut *conn, id).await?;
    let workstream = store::get(&mut conn, of.ok_or(Error::NoPiece)?).await?;
    let workstream = workstream.ok_or(Error::NoPiece)?;
    let piece = workstream.piece(id).ok_or(Error::NoPiece)?.clone();
    Ok((workstream, piece))
}

/// How much a workstream does with no person (WKS-018).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "WorkstreamLevel")]
pub enum Level {
    /// The person starts each piece and merges.
    Propose,
    /// The lead starts the pieces that the person accepted. The person merges.
    Work,
    /// The lead starts its own pieces, and the hub merges.
    FullAuto,
}

impl Level {
    /// The stored word.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Propose => "propose",
            Self::Work => "work",
            Self::FullAuto => "full_auto",
        }
    }

    fn parse(word: &str) -> Option<Self> {
        match word {
            "propose" => Some(Self::Propose),
            "work" => Some(Self::Work),
            "full_auto" => Some(Self::FullAuto),
            _ => None,
        }
    }

    /// Whether the lead may start a piece (WKS-015).
    #[must_use]
    pub const fn lead_starts(self, accepted: bool) -> bool {
        match self {
            Self::Propose => false,
            Self::Work => accepted,
            Self::FullAuto => true,
        }
    }

    /// Whether the hub merges with no person (WKS-019).
    #[must_use]
    pub const fn hub_merges(self) -> bool {
        matches!(self, Self::FullAuto)
    }
}
