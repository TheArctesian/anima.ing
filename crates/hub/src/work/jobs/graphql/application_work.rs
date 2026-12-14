//! `applicationWork`: the result of each item of container work of an application, newest first,
//! with its time and the person who queued it (HOST-036; R-691). The actor names a person:
//! login or browser token only (D-23, R-100).

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Enum, ID, SimpleObject};
use chrono::{DateTime, Utc};

use super::view::WorkJobState;
use crate::{
    api_errors::internal,
    fleet::events::Operator,
    paging::PageEnd,
    work::jobs::{Error, State, store::history::WorkRow},
};

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum ApplicationWorkKind {
    Install,
    Update,
    Remove,
    Back,
}

#[derive(SimpleObject)]
#[graphql(name = "ApplicationWorkItem")]
pub(super) struct ApplicationWorkEntry {
    /// The job ID.
    id: ID,
    kind: ApplicationWorkKind,
    state: WorkJobState,
    /// A fixed code (K10 Section 7); null while the item runs or when it ended well.
    reason: Option<String>,
    queued_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    /// The person who queued the item; Anima when the hub queued it or when its audit entry is gone.
    actor_name: String,
}

#[derive(SimpleObject)]
pub(super) struct ApplicationWorkConnection {
    nodes: Vec<ApplicationWorkEntry>,
    page_info: PageEnd,
}

fn entry(row: WorkRow) -> async_graphql::Result<ApplicationWorkEntry> {
    let kind = match (row.work_type.as_str(), row.update) {
        ("application_back", _) => ApplicationWorkKind::Back,
        ("application_remove", _) => ApplicationWorkKind::Remove,
        ("application_apply", true) => ApplicationWorkKind::Update,
        ("application_apply", false) => ApplicationWorkKind::Install,
        _ => return Err(internal(Error::Unreadable)),
    };
    let state = State::from_stored(&row.state).ok_or_else(|| internal(Error::Unreadable))?;
    Ok(ApplicationWorkEntry {
        id: ID::from(row.id),
        kind,
        state: state.into(),
        reason: row.reason,
        queued_at: row.created_at,
        ended_at: row.ended_at,
        actor_name: row
            .actor_name
            .unwrap_or_else(|| Operator::HUB_NAME.to_owned()),
    })
}

pub(super) fn page(
    mut rows: Vec<WorkRow>,
    limit: usize,
) -> async_graphql::Result<ApplicationWorkConnection> {
    let has_next_page = rows.len() > limit;
    rows.truncate(limit);
    let end_cursor = rows
        .last()
        .map(|row| format!("{}/{}", row.created_at.to_rfc3339(), row.id));
    Ok(ApplicationWorkConnection {
        nodes: rows.into_iter().map(entry).collect::<Result<_, _>>()?,
        page_info: PageEnd {
            has_next_page,
            end_cursor,
        },
    })
}
