//! What a piece links to, and what the hub reads of its pull request (WKS-004, WKS-006). A read of
//! GitHub is outside the transaction, so each write here first locks the workstream and then
//! leaves out an answer that is older than the record.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::{
    Error,
    changes::{locked_piece, reread_piece},
    model::{Found, Link, Linked, Piece, Reading, Seen, Workstream},
    store,
};
use crate::ids::{WorkstreamId, WorkstreamPieceId};

/// The most threads of one piece.
const THREADS_MAX: usize = 100;

/// Links a thread, an issue or a pull request that the caller saw exists. A new issue or pull
/// request takes the place of the one before, also after a merge, so a wrong link can be corrected.
///
/// # Errors
/// `NoPiece`; `Invalid` for more than 100 threads; `PullRequestTaken` for the pull request of a
/// different piece.
pub async fn link(
    conn: &mut PgConnection,
    id: WorkstreamPieceId,
    link: &Link,
    now: DateTime<Utc>,
) -> Result<(Workstream, Piece), Error> {
    let (workstream, piece) = locked_piece(conn, id).await?;
    match link {
        Link::Thread(thread) => {
            if piece.threads.len() >= THREADS_MAX && !piece.threads.contains(thread) {
                let full = "A piece has at most 100 threads.";
                return Err(Error::invalid("link.threadId", full));
            }
            store::link_thread(&mut *conn, id, *thread, now).await?;
        }
        Link::Issue(number) => store::link_issue(&mut *conn, id, *number, now).await?,
        Link::PullRequest(found) => {
            if !(piece.pull_request.as_ref()).is_some_and(|stored| is_newer(stored, found)) {
                store::link_pull_request(&mut *conn, id, found, now).await?;
                store::finish_merged(&mut *conn, workstream.id).await?;
            }
        }
    }
    reread_piece(conn, (workstream.id, id)).await
}

/// Whether the record already has the pull request that was found, with a newer fact or with an
/// end that an answer of GitHub cannot take back.
fn is_newer(stored: &Linked, found: &Found) -> bool {
    let ended =
        stored.finishes || (stored.merged().is_some() && !matches!(found.seen, Seen::Merged(_)));
    stored.number == found.number && (stored.revision != found.before || ended)
}

/// Stores the reads of the pull requests of one workstream. Gives the workstream as it is then when
/// a fact is new; `None` when none is, or when the workstream is gone.
pub(super) async fn see(
    conn: &mut PgConnection,
    of: WorkstreamId,
    readings: &[Reading],
    now: DateTime<Utc>,
) -> Result<Option<Workstream>, Error> {
    store::lock_row(&mut *conn, of).await?;
    store::see(&mut *conn, of, readings, now).await?;
    if readings.iter().all(|reading| reading.seen.is_none()) {
        return Ok(None);
    }
    store::finish_merged(&mut *conn, of).await?;
    store::get(conn, of).await
}
