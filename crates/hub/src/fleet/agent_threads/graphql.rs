mod marks;
mod question;
pub use marks::{HistoryQuery, MarkMutation};
mod remote;
/// The K1 enum `AgentThreadLaunchProgram`, which the bots of Code also name (TH189).
pub(crate) use remote::LaunchProgram;
pub use remote::{RemoteMutation, RemoteQuery, SessionStartMutation};

use std::{collections::VecDeque, time::Duration};

use async_graphql::{Context, ID, Json, Object, Result, SimpleObject, Subscription};
use chrono::{DateTime, Utc};
use futures_util::{Stream, stream};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    arrivals::{Arrivals, Follower},
    model::{Entry, Filter, Question, Summary},
    store,
};
use crate::{
    api_errors::{FieldError, internal, invalid, pool, schema_dependency},
    engine::extensions::{self, CODE},
    fleet::access::{Authenticated, person_only},
    paging::PageEnd,
};

/// Refuses the start of a session while Code is off (EXT-022). Only a start asks: a session that runs
/// is still read, prompted and stopped.
pub(super) async fn code_is_on(ctx: &Context<'_>) -> Result<()> {
    extensions::require_on(pool(ctx)?, CODE)
        .await
        .map_err(extensions::Error::into_graphql)
}

#[derive(SimpleObject)]
struct AgentThreadSummary {
    id: ID,
    /// The node of the thread; null only when `on_hub` is true.
    device_id: Option<ID>,
    program: String,
    state: String,
    title: String,
    started_at: DateTime<Utc>,
    activity_at: DateTime<Utc>,
    repository: Option<String>,
    /// The open question while the thread needs the person (TH185); an answer goes through
    /// `answerAgentThreadRequest` with the request it names.
    question: Option<AgentThreadOpenQuestion>,
    /// True when the thread runs on the hub (a run of a bot on the runner of the hub, OD-THR140).
    on_hub: bool,
    /// The newest prompt of the person, or the start of the thread.
    prompted_at: DateTime<Utc>,
    marks: marks::AgentThreadMarks,
}

/// A question of the agent, as the device uploaded it: text from a device, never an instruction.
#[derive(SimpleObject)]
struct AgentThreadOpenQuestion {
    /// The request of the runner that an answer names.
    request: ID,
    text: String,
    /// Empty when one tap cannot answer the request; the thread then shows the whole request.
    choices: Vec<String>,
}

#[derive(SimpleObject)]
struct AgentThreadPage {
    nodes: Vec<AgentThreadSummary>,
    page_info: PageEnd,
}

#[derive(SimpleObject)]
pub(super) struct AgentThreadEntry {
    sequence: String,
    content: Json<serde_json::Value>,
}

impl AgentThreadEntry {
    /// An entry as a device gave it: data, never an instruction.
    pub(super) fn of(sequence: i64, content: serde_json::Value) -> Self {
        Self {
            sequence: sequence.to_string(),
            content: Json(content),
        }
    }
}

#[derive(SimpleObject)]
struct AgentThreadSnapshot {
    summary: AgentThreadSummary,
    entries: Vec<AgentThreadEntry>,
    last_sequence: String,
}

#[derive(Default)]
pub struct Query;

#[Object(name = "AgentThreadsQuery")]
impl Query {
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 list takes four independent filters"
    )]
    async fn agent_threads(
        &self,
        ctx: &Context<'_>,
        device: Option<ID>,
        program: Option<String>,
        project: Option<String>,
        state: Option<String>,
        #[graphql(default = 50)] first: i32,
        after: Option<String>,
    ) -> Result<AgentThreadPage> {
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
            state,
            after: after.as_deref().map(cursor).transpose()?,
        };
        let mut rows = store::list(pool(ctx)?, filter, i64::from(first) + 1)
            .await
            .map_err(internal)?;
        let has_next_page = rows.len() > limit;
        rows.truncate(limit);
        Ok(AgentThreadPage {
            page_info: PageEnd {
                end_cursor: rows
                    .last()
                    .map(|row| format!("{}/{}", row.activity_at.to_rfc3339(), row.id)),
                has_next_page,
            },
            nodes: rows.into_iter().map(Into::into).collect(),
        })
    }

    #[graphql(guard = "Authenticated")]
    async fn agent_thread(&self, ctx: &Context<'_>, id: ID) -> Result<Option<AgentThreadSnapshot>> {
        person_only(ctx)?;
        let id = id.parse().map_err(|_| bad("id"))?;
        let Some((summary, entries)) = store::snapshot(pool(ctx)?, id).await.map_err(internal)?
        else {
            return Ok(None);
        };
        let last_sequence = entries.last().map_or(0, |entry| entry.sequence).to_string();
        Ok(Some(AgentThreadSnapshot {
            summary: summary.into(),
            entries: entries.into_iter().map(Into::into).collect(),
            last_sequence,
        }))
    }
}

#[derive(Default)]
pub struct Subscription;

#[Subscription(name = "AgentThreadsSubscription")]
impl Subscription {
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "the Subscription macro requires async resolvers"
    )]
    async fn agent_thread_entries(
        &self,
        ctx: &Context<'_>,
        id: ID,
        after_sequence: String,
    ) -> Result<impl Stream<Item = Result<AgentThreadEntry>>> {
        person_only(ctx)?;
        let id = id.parse().map_err(|_| bad("id"))?;
        let sequence = sequence(&after_sequence).ok_or_else(|| bad("afterSequence"))?;
        Ok(stream::unfold(
            Some(Position {
                pool: pool(ctx)?.clone(),
                id,
                sequence,
                pending: VecDeque::new(),
                // Followed before the first read, so an entry committed after that read wakes it.
                follower: schema_dependency::<Arrivals>(ctx)?.follow(id),
            }),
            next,
        ))
    }
}

/// The longest time between two reads of a followed thread: a wake-up can be lost.
const READ_AGAIN: Duration = Duration::from_millis(500);

/// The place of one subscription in its thread.
struct Position {
    pool: PgPool,
    id: Uuid,
    sequence: i64,
    pending: VecDeque<Entry>,
    follower: Follower,
}

async fn next(position: Option<Position>) -> Option<(Result<AgentThreadEntry>, Option<Position>)> {
    let mut place = position?;
    loop {
        if let Some(entry) = place.pending.pop_front() {
            place.sequence = entry.sequence;
            return Some((Ok(entry.into()), Some(place)));
        }
        place.follower.catch_up();
        match store::entries(&place.pool, place.id, place.sequence).await {
            Ok(rows) if rows.is_empty() => place.follower.wait(READ_AGAIN).await,
            Ok(rows) => place.pending = rows.into(),
            Err(error) => return Some((Err(internal(error)), None)),
        }
    }
}

fn sequence(text: &str) -> Option<i64> {
    text.parse()
        .ok()
        .filter(|sequence| (0..=(1_i64 << 53) - 1).contains(sequence))
}

pub(super) fn bad(field: &'static str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, "Invalid thread query value.")])
}

pub(super) fn cursor(encoded: &str) -> Result<(DateTime<Utc>, Uuid)> {
    let (time, id) = encoded.split_once('/').ok_or_else(|| bad("after"))?;
    Ok((
        time.parse().map_err(|_| bad("after"))?,
        id.parse().map_err(|_| bad("after"))?,
    ))
}

impl From<Summary> for AgentThreadSummary {
    fn from(row: Summary) -> Self {
        Self {
            id: ID(row.id.to_string()),
            on_hub: row.device_id.is_none(),
            device_id: row.device_id.map(|device| ID(device.to_string())),
            program: row.program,
            state: row.state,
            title: row.title,
            started_at: row.started_at,
            activity_at: row.activity_at,
            repository: row.repository,
            prompted_at: row.prompted_at,
            marks: row.marks.0.into(),
            question: row.asked.as_ref().and_then(question::open).map(Into::into),
        }
    }
}

impl From<Question> for AgentThreadOpenQuestion {
    fn from(question: Question) -> Self {
        Self {
            request: ID(question.request.to_string()),
            text: question.text,
            choices: question.choices,
        }
    }
}

impl From<Entry> for AgentThreadEntry {
    fn from(row: Entry) -> Self {
        Self::of(row.sequence, row.content)
    }
}
