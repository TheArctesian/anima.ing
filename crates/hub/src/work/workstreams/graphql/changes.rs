//! The mutations of workstreams. Each is of the person only: a login, a browser or a command-line
//! token, never an API key, and never a request that declares an AI agent (WKS-030). Each writes
//! its change and its audit entry in one transaction, and answers from the facts that the hub
//! holds: a change that is stored never fails because GitHub cannot be read.

mod link;
mod stop;

pub use self::stop::StopMutation;

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::{
    error::{bad_id, to_graphql},
    input::{WorkstreamInput, WorkstreamLinkInput, WorkstreamPieceDecision, WorkstreamPieceInput},
    types::{Workstream, WorkstreamDecision, WorkstreamPiece},
    workstream_id,
};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, person_only},
        events::{ActorKind, Operator, Trail, TrailEntry},
    },
    ids::WorkstreamPieceId,
    work::{
        projects,
        workstreams::{
            self, Error, definition, facts, lead,
            model::{self, Course, Definition},
            trail,
        },
    },
};

/// Refuses each caller that is not the person, with FORBIDDEN, and gives the time of the change.
fn person(ctx: &Context<'_>) -> Result<DateTime<Utc>> {
    person_only(ctx)?;
    if schema_dependency::<Operator>(ctx)?.actor.kind() == ActorKind::Agent {
        return Err(coded(
            "An AI agent cannot change a workstream. Ask the person.",
            ErrorCode::Forbidden,
        ));
    }
    Ok(schema_dependency::<Arc<dyn Clock>>(ctx)?.now())
}

/// A transaction of one change.
type Change = Transaction<'static, Postgres>;

/// Writes the audit entry of the change and commits both.
async fn finish(ctx: &Context<'_>, mut tx: Change, entry: TrailEntry) -> Result<()> {
    let trail = Trail::from_context(ctx)?;
    trail.write(&mut tx, entry).await.map_err(internal)?;
    commit(tx).await
}

async fn checked(ctx: &Context<'_>, input: WorkstreamInput) -> Result<Definition> {
    let definition = definition::check(input.into()).map_err(|fields| invalid(&fields))?;
    let verified = workstreams::verify(pool(ctx)?, &definition).await;
    verified.map_err(to_graphql)?;
    Ok(definition)
}

/// The workstream as K1 shows it, from the facts that the hub holds.
async fn shown(tx: &mut Change, workstream: model::Workstream) -> Result<Workstream> {
    let activity = facts::activity(&mut **tx, std::slice::from_ref(&workstream)).await;
    let activity = activity.map_err(to_graphql)?;
    Ok(Workstream::shown(workstream, &activity))
}

/// The piece as K1 shows it, from the facts that the hub holds.
async fn shown_piece(
    tx: &mut Change,
    (workstream, piece): (model::Workstream, model::Piece),
) -> Result<WorkstreamPiece> {
    let activity = facts::activity(&mut **tx, std::slice::from_ref(&workstream)).await;
    let activity = activity.map_err(to_graphql)?;
    let level = workstream.definition.level;
    Ok(WorkstreamPiece::shown(piece, level, &activity))
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "WorkstreamMutation")]
impl Mutation {
    /// Makes a workstream (WKS-001).
    #[graphql(guard = "Authenticated")]
    async fn make_workstream(
        &self,
        ctx: &Context<'_>,
        input: WorkstreamInput,
    ) -> Result<Workstream> {
        let now = person(ctx)?;
        let definition = checked(ctx, input).await?;
        let mut tx = begin(ctx).await?;
        let made = workstreams::make(&mut tx, &definition, now).await;
        let made = made.map_err(to_graphql)?;
        let entry = trail::made(&made);
        let answer = shown(&mut tx, made).await?;
        finish(ctx, tx, entry).await?;
        Ok(answer)
    }

    /// Replaces the definition of a workstream (WKS-002, WKS-018).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn change_workstream(
        &self,
        ctx: &Context<'_>,
        id: ID,
        revision: i32,
        input: WorkstreamInput,
    ) -> Result<Workstream> {
        let now = person(ctx)?;
        let id = workstream_id("id", &id)?;
        let definition = checked(ctx, input).await?;
        let mut tx = begin(ctx).await?;
        let changed = workstreams::change(&mut tx, (id, revision), &definition, now).await;
        let (before, after) = changed.map_err(to_graphql)?;
        let entry = trail::changed(&before, &after);
        let answer = shown(&mut tx, after).await?;
        finish(ctx, tx, entry).await?;
        Ok(answer)
    }

    /// Sets whether a workstream goes on (WKS-001).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn set_workstream_state(
        &self,
        ctx: &Context<'_>,
        id: ID,
        revision: i32,
        state: Course,
    ) -> Result<Workstream> {
        let now = person(ctx)?;
        let id = workstream_id("id", &id)?;
        let mut tx = begin(ctx).await?;
        let set = workstreams::set_state(&mut tx, (id, revision), state, now).await;
        let set = set.map_err(to_graphql)?;
        let entry = trail::state_set(&set);
        let answer = shown(&mut tx, set).await?;
        finish(ctx, tx, entry).await?;
        Ok(answer)
    }

    /// Deletes the record of a workstream; the threads stay.
    #[graphql(guard = "Authenticated")]
    async fn delete_workstream(&self, ctx: &Context<'_>, id: ID, confirm: String) -> Result<ID> {
        person(ctx)?;
        let mut tx = begin(ctx).await?;
        let deleted = workstreams::delete(&mut tx, workstream_id("id", &id)?, &confirm).await;
        let deleted = deleted.map_err(to_graphql)?;
        finish(ctx, tx, trail::deleted(&deleted)).await?;
        Ok(ID(deleted.id.to_string()))
    }

    /// Adds an accepted piece (WKS-005).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn add_workstream_piece(
        &self,
        ctx: &Context<'_>,
        workstream: ID,
        request: ID,
        input: WorkstreamPieceInput,
    ) -> Result<WorkstreamPiece> {
        let now = person(ctx)?;
        let of = workstream_id("workstream", &workstream)?;
        let request: Uuid = request.parse().map_err(|_| bad_id("request"))?;
        let outline = definition::check_piece(input.into()).map_err(|fields| invalid(&fields))?;
        let project = match outline.repository {
            Some(repository) => projects::project_of_repository(pool(ctx)?, repository)
                .await
                .map_err(|error| to_graphql(Error::Database(error)))?,
            None => None,
        };
        let mut tx = begin(ctx).await?;
        let added = workstreams::add_piece(&mut tx, (of, request), (&outline, project), now).await;
        let added = added.map_err(to_graphql)?;
        let entry = (added.made).then(|| trail::piece_added(of, &added.piece));
        let answer = shown_piece(&mut tx, (added.workstream, added.piece)).await?;
        if let Some(entry) = entry {
            finish(ctx, tx, entry).await?;
        }
        Ok(answer)
    }

    /// Accepts, drops or finishes a piece (WKS-006).
    #[graphql(guard = "Authenticated")]
    async fn decide_workstream_piece(
        &self,
        ctx: &Context<'_>,
        id: ID,
        decision: WorkstreamPieceDecision,
    ) -> Result<WorkstreamPiece> {
        let now = person(ctx)?;
        let id: WorkstreamPieceId = id.parse().map_err(|_| bad_id("id"))?;
        let mut tx = begin(ctx).await?;
        let decided = workstreams::decide_piece(&mut tx, id, decision.into(), now).await;
        let decided = decided.map_err(to_graphql)?;
        let entry = trail::piece_decided(decided.0.id, &decided.1);
        let answer = shown_piece(&mut tx, decided).await?;
        finish(ctx, tx, entry).await?;
        Ok(answer)
    }

    /// Gives the pieces a new order (WKS-008).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn order_workstream_pieces(
        &self,
        ctx: &Context<'_>,
        workstream: ID,
        revision: i32,
        pieces: Vec<ID>,
    ) -> Result<Workstream> {
        let now = person(ctx)?;
        let of = workstream_id("workstream", &workstream)?;
        let pieces: Vec<WorkstreamPieceId> = (pieces.iter())
            .map(|id| id.parse().map_err(|_| bad_id("pieces")))
            .collect::<Result<_>>()?;
        let mut tx = begin(ctx).await?;
        let ordered = workstreams::order(&mut tx, (of, revision), &pieces, now).await;
        let ordered = ordered.map_err(to_graphql)?;
        let entry = trail::ordered(&ordered);
        let answer = shown(&mut tx, ordered).await?;
        finish(ctx, tx, entry).await?;
        Ok(answer)
    }

    /// Links a thread, an issue or a pull request to a piece (WKS-004).
    #[graphql(guard = "Authenticated")]
    async fn link_workstream_piece(
        &self,
        ctx: &Context<'_>,
        id: ID,
        link: WorkstreamLinkInput,
    ) -> Result<WorkstreamPiece> {
        let now = person(ctx)?;
        let id: WorkstreamPieceId = id.parse().map_err(|_| bad_id("id"))?;
        let link = link::found(ctx, id, &link).await?;
        let mut tx = begin(ctx).await?;
        let linked = workstreams::link(&mut tx, id, &link, now).await;
        let linked = linked.map_err(to_graphql)?;
        let entry = trail::linked(linked.0.id, &linked.1, &link);
        let answer = shown_piece(&mut tx, linked).await?;
        finish(ctx, tx, entry).await?;
        Ok(answer)
    }

    /// Answers an open question, or changes a decision (WKS-023, WKS-024).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn decide_workstream_question(
        &self,
        ctx: &Context<'_>,
        id: ID,
        revision: i32,
        answer: String,
        reason: Option<String>,
    ) -> Result<WorkstreamDecision> {
        let now = person(ctx)?;
        let id = id.parse().map_err(|_| bad_id("id"))?;
        let chosen = workstreams::Answer {
            answer: &answer,
            reason: reason.as_deref(),
        };
        let mut tx = begin(ctx).await?;
        let decided = workstreams::decide_question(&mut tx, (id, revision), &chosen, now).await;
        let (workstream, decision) = decided.map_err(to_graphql)?;
        finish(ctx, tx, trail::question_decided(workstream.id, &decision)).await?;
        Ok(decision.into())
    }

    /// Writes to the lead, which its next run gets (WKS-048).
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::too_many_arguments,
        reason = "the K1 root takes these arguments"
    )]
    async fn tell_workstream_lead(
        &self,
        ctx: &Context<'_>,
        workstream: ID,
        request: ID,
        text: String,
    ) -> Result<Workstream> {
        let now = person(ctx)?;
        let of = workstream_id("workstream", &workstream)?;
        let request: Uuid = request.parse().map_err(|_| bad_id("request"))?;
        let mut tx = begin(ctx).await?;
        let told = lead::telling::tell(&mut tx, (of, request), &text, now).await;
        let (workstream, added) = told.map_err(to_graphql)?;
        let answer = shown(&mut tx, workstream).await?;
        if added {
            finish(ctx, tx, trail::lead_told(of, request)).await?;
        }
        Ok(answer)
    }
}
