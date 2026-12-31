//! Stop everything (WKS-029, WKS-054): no agent of the workstream starts, and each one that the hub
//! started for it ends.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::reread;
use crate::{
    fleet::agent_threads::{self, Activity},
    ids::WorkstreamId,
    work::workstreams::{
        Error,
        model::{Course, Workstream},
        store,
    },
};

/// The workstream after the stop, and its threads that did not rest (WKS-057).
pub struct Stopped {
    pub workstream: Workstream,
    /// Their computer has the stop, or gets it now.
    pub stopped: Vec<Uuid>,
    /// The hub keeps the stop until their computer is back.
    pub waiting: Vec<Uuid>,
    /// Only the person at their computer can stop them.
    pub not_stopped: Vec<Uuid>,
}

/// Pauses an active workstream and stops each launch that the hub made for it. A finished one stays
/// finished. It needs no revision: a stop is never refused because something changed.
///
/// # Errors
/// `NotFound` or `Database`.
pub async fn stop(
    conn: &mut PgConnection,
    id: WorkstreamId,
    now: DateTime<Utc>,
) -> Result<Stopped, Error> {
    let before = store::lock(conn, id).await?.ok_or(Error::NotFound)?;
    if before.course == Course::Active {
        store::set_course(&mut *conn, id, Course::Paused, now).await?;
    }
    let launches = store::launches(&mut *conn, id).await?;
    store::stop_starts(&mut *conn, &launches).await?;
    let stopping = agent_threads::stop_launches(conn, &launches).await?;
    for launch in stopping.unknown {
        // Its start is written and the computer does not see it yet: now it never does.
        store::end_start(&mut *conn, launch, false).await?;
    }
    let linked: Vec<Uuid> = (before.pieces.iter())
        .flat_map(|piece| piece.threads.iter().copied())
        .collect();
    let activity = agent_threads::activity(&mut *conn, &linked).await?;
    let answered: HashSet<Uuid> = (stopping.stopped.iter())
        .chain(&stopping.waiting)
        .chain(&stopping.out_of_reach)
        .copied()
        .collect();
    let mut not_stopped = stopping.out_of_reach;
    not_stopped.extend(
        (activity.into_iter())
            .filter(|(thread, does)| *does != Activity::Rests && !answered.contains(thread))
            .map(|(thread, _)| thread),
    );
    not_stopped.sort_unstable();
    Ok(Stopped {
        workstream: reread(conn, id).await?,
        stopped: stopping.stopped,
        waiting: stopping.waiting,
        not_stopped,
    })
}
