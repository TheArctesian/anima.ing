//! The marks of the shelves of a thread, and the entries before the ones that a client holds.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the GraphQL enum derive generates async trait impls"
)]

use agent_threads::control::ListingChange;
use async_graphql::{Context, Enum, ID, InputObject, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire::ThreadMarks;

use super::{AgentThreadEntry, AgentThreadSummary, bad, sequence};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    fleet::{
        access::{Authenticated, person_only},
        agent_threads::{
            marks::{self, Refused},
            store,
        },
        events::{ActorKind, Operator},
    },
};

/// When the person last settled, took back, snoozed or woke a thread; the clients work out the
/// shelf from it (TH61).
#[derive(SimpleObject)]
pub(super) struct AgentThreadMarks {
    settled_at: Option<DateTime<Utc>>,
    unsettled_at: Option<DateTime<Utc>>,
    snoozed_at: Option<DateTime<Utc>>,
    snoozed_until: Option<DateTime<Utc>>,
    woke_at: Option<DateTime<Utc>>,
}

impl From<ThreadMarks> for AgentThreadMarks {
    fn from(marks: ThreadMarks) -> Self {
        Self {
            settled_at: marks.settled_at,
            unsettled_at: marks.unsettled_at,
            snoozed_at: marks.snoozed_at,
            snoozed_until: marks.snoozed_until,
            woke_at: marks.woke_at,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum AgentThreadMarkKind {
    Settle,
    Unsettle,
    Snooze,
    Wake,
}

#[derive(InputObject)]
struct AgentThreadMarkInput {
    kind: AgentThreadMarkKind,
    /// The end of a snooze, and of nothing else.
    until: Option<DateTime<Utc>>,
}

impl AgentThreadMarkInput {
    fn change(&self) -> Result<ListingChange> {
        match (self.kind, self.until) {
            (AgentThreadMarkKind::Settle, None) => Ok(ListingChange::Settle { on: true }),
            (AgentThreadMarkKind::Unsettle, None) => Ok(ListingChange::Settle { on: false }),
            (AgentThreadMarkKind::Wake, None) => Ok(ListingChange::Wake),
            (AgentThreadMarkKind::Snooze, Some(until)) => Ok(ListingChange::Snooze { until }),
            _ => Err(bad("until")),
        }
    }
}

#[derive(Default)]
pub struct HistoryQuery;

#[Object(name = "AgentThreadHistoryQuery")]
impl HistoryQuery {
    #[graphql(guard = "Authenticated")]
    async fn agent_thread_history(
        &self,
        ctx: &Context<'_>,
        id: ID,
        before_sequence: String,
    ) -> Result<Vec<AgentThreadEntry>> {
        person_only(ctx)?;
        let id = id.parse().map_err(|_| bad("id"))?;
        let before = sequence(&before_sequence).ok_or_else(|| bad("beforeSequence"))?;
        let entries = store::entries_before(pool(ctx)?, id, before)
            .await
            .map_err(internal)?;
        Ok(entries.into_iter().map(Into::into).collect())
    }
}

/// The refusal for a request that declares an AI agent.
const NOT_THE_PERSON: &str =
    "Only the person can settle, snooze or wake a thread, and this request comes from an AI agent.";

#[derive(Default)]
pub struct MarkMutation;

#[Object(name = "AgentThreadMarkMutation")]
impl MarkMutation {
    #[graphql(guard = "Authenticated")]
    async fn mark_agent_thread(
        &self,
        ctx: &Context<'_>,
        thread: ID,
        change: AgentThreadMarkInput,
    ) -> Result<AgentThreadSummary> {
        person_only(ctx)?;
        // The runner lets no agent change a listing (R-780 item 3, MCP-005), so the hub does not.
        if schema_dependency::<Operator>(ctx)?.actor.kind() == ActorKind::Agent {
            return Err(coded(NOT_THE_PERSON, ErrorCode::Forbidden));
        }
        let id = thread.parse().map_err(|_| bad("thread"))?;
        match marks::change(pool(ctx)?, id, &change.change()?, Utc::now()).await {
            Ok(summary) => Ok(summary.into()),
            Err(Refused::UnknownThread) => Err(bad("thread")),
            Err(Refused::SnoozeTime) => Err(bad("until")),
            Err(Refused::Database(error)) => Err(internal(error)),
        }
    }
}
