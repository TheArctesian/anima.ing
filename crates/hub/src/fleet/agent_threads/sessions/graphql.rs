//! `agentSessionReferences` and `agentSessionContent` (K1; THR-286 to THR-288, TH200), and the
//! import and the start of a session (TH208, Section 6.16.1, R-770).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

mod imports;

use std::time::Duration;

use async_graphql::{Context, Enum, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire::{SessionContentState, SessionRead, after_sequence};
use tokio::time::Instant;
use uuid::Uuid;

use super::{
    model::{Filter, Reference},
    reads::{Answer, Reads, Refusal},
    store,
};
use crate::{
    api_errors::{internal, pool, schema_dependency},
    fleet::{
        access::{Authenticated, person_only},
        agent_threads::graphql::{AgentThreadEntry, bad, cursor},
    },
    paging::PageEnd,
};

pub use imports::Mutation;

/// How long a read waits for its node's content (K8 Section 13.2).
const READ_WAIT: Duration = Duration::from_secs(15);

#[derive(SimpleObject)]
pub(super) struct AgentSessionReference {
    id: ID,
    device_id: ID,
    program: String,
    /// The identifier of the session in its program.
    session_id: String,
    local_model: Option<String>,
    repository: Option<String>,
    title: String,
    started_at: DateTime<Utc>,
    activity_at: DateTime<Utc>,
    /// When the session was imported into Code; null when it is not (OD-THR148 A).
    imported_at: Option<DateTime<Utc>>,
    /// False when the node no longer lists the session; the hub keeps it only while imported.
    listed: bool,
}

#[derive(SimpleObject)]
struct AgentSessionReferencePage {
    nodes: Vec<AgentSessionReference>,
    page_info: PageEnd,
}

/// Why a read of a session gives content or none (THR-288).
#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AgentSessionReadState {
    Read,
    NodeDown,
    Gone,
    Unavailable,
    /// The switch of OD-THR19 is off on the node (R-769).
    NotShared,
}

/// The content of a session, read from its node through the hub, which keeps none of it.
#[derive(SimpleObject)]
struct AgentSessionContent {
    reference: AgentSessionReference,
    state: AgentSessionReadState,
    entries: Vec<AgentThreadEntry>,
    more: bool,
}

#[derive(Default)]
pub struct Query;

#[Object(name = "AgentSessionReferencesQuery")]
impl Query {
    /// API keys may list references: they hold no content (THR-287, THR-289).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "each filter of K1 `agentSessionReferences` is one GraphQL argument"
    )]
    async fn agent_session_references(
        &self,
        ctx: &Context<'_>,
        device: Option<ID>,
        program: Option<String>,
        project: Option<String>,
        imported: Option<bool>,
        #[graphql(default = 50)] first: i32,
        after: Option<String>,
    ) -> Result<AgentSessionReferencePage> {
        let limit = usize::try_from(first)
            .ok()
            .filter(|limit| (1..=200).contains(limit))
            .ok_or_else(|| bad("first"))?;
        let filter = Filter {
            device: device
                .map(|id| id.parse().map_err(|_| bad("device")))
                .transpose()?,
            program,
            project,
            imported,
            after: after.as_deref().map(cursor).transpose()?,
        };
        let mut rows = store::list(pool(ctx)?, filter, i64::from(first) + 1)
            .await
            .map_err(internal)?;
        let has_next_page = rows.len() > limit;
        rows.truncate(limit);
        Ok(AgentSessionReferencePage {
            page_info: PageEnd {
                end_cursor: rows
                    .last()
                    .map(|row| format!("{}/{}", row.activity_at.to_rfc3339(), row.id)),
                has_next_page,
            },
            nodes: rows.into_iter().map(Into::into).collect(),
        })
    }

    /// A person login only, never an API key: the content can hold a secret (THR-029, MCP-004).
    #[graphql(guard = "Authenticated")]
    async fn agent_session_content(
        &self,
        ctx: &Context<'_>,
        id: ID,
        after: Option<String>,
    ) -> Result<Option<AgentSessionContent>> {
        person_only(ctx)?;
        let id: Uuid = id.parse().map_err(|_| bad("id"))?;
        let after = match after {
            None => None,
            Some(text) => {
                let sequence = after_sequence(&text).ok_or_else(|| bad("after"))?;
                Some((text, sequence))
            }
        };
        let Some(reference) = store::reference(pool(ctx)?, id).await.map_err(internal)? else {
            return Ok(None);
        };
        let reads = schema_dependency::<Reads>(ctx)?;
        let (state, entries, more) = read(reads, &reference, after).await;
        Ok(Some(AgentSessionContent {
            reference: reference.into(),
            state,
            entries,
            more,
        }))
    }
}

/// Asks the node of `reference` and waits for its answer; every failure is a state, never an
/// error that could carry what the node sent.
async fn read(
    reads: &Reads,
    reference: &Reference,
    after: Option<(String, i64)>,
) -> (AgentSessionReadState, Vec<AgentThreadEntry>, bool) {
    let (after_text, after) = after.unzip();
    let ask = SessionRead {
        read: Uuid::new_v4(),
        program: reference.program.clone(),
        id: reference.session_id.clone(),
        after: after_text,
    };
    let mut pending = match reads.ask(reference.device_id, (ask, after), Instant::now()) {
        Ok(pending) => pending,
        Err(refusal) => return (refused(&refusal), Vec::new(), false),
    };
    let answer = tokio::time::timeout(READ_WAIT, &mut pending.answer).await;
    let Ok(Ok(answer)) = answer else {
        return (AgentSessionReadState::NodeDown, Vec::new(), false);
    };
    match answer {
        Answer::Broken => (AgentSessionReadState::Unavailable, Vec::new(), false),
        Answer::Content(content) => match content.state {
            SessionContentState::Gone => (AgentSessionReadState::Gone, Vec::new(), false),
            SessionContentState::NotShared => (AgentSessionReadState::NotShared, Vec::new(), false),
            SessionContentState::Read => (
                AgentSessionReadState::Read,
                content
                    .entries
                    .into_iter()
                    .map(|entry| AgentThreadEntry::of(entry.sequence, entry.content))
                    .collect(),
                content.more,
            ),
        },
    }
}

const fn refused(refusal: &Refusal) -> AgentSessionReadState {
    match refusal {
        Refusal::NodeDown => AgentSessionReadState::NodeDown,
        Refusal::Busy => AgentSessionReadState::Unavailable,
    }
}

impl From<Reference> for AgentSessionReference {
    fn from(row: Reference) -> Self {
        Self {
            id: ID(row.id.to_string()),
            device_id: ID(row.device_id.to_string()),
            program: row.program,
            session_id: row.session_id,
            local_model: row.local_model,
            repository: row.repository,
            title: row.title,
            started_at: row.started_at,
            activity_at: row.activity_at,
            imported_at: row.imported_at,
            listed: row.listed,
        }
    }
}
