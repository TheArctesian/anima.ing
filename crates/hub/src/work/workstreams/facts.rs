//! The facts that give the state of a piece (WKS-006): what its threads do, as the hub's summaries
//! say, and what GitHub says of its pull request. When GitHub cannot be read, the last fact that
//! the hub stored counts, so no failure shows a merge that the hub did not see.

use std::{collections::HashMap, sync::Arc};

use async_graphql::{Context, Error as GraphQlError, Result};
use async_trait::async_trait;
use futures_util::{StreamExt as _, stream};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::{
    Error, Level,
    graphql::to_graphql,
    links,
    model::{Course, Linked, Merged, Piece, Reading, Seen, Standing, Workstream},
    pieces::{self, Facts, Note, State, Threads},
};
use crate::{
    api_errors::{ErrorCode, begin, commit, schema_dependency},
    clock::Clock,
    fleet::agent_threads::{self, Activity},
    ids::{RepositoryId, WorkstreamId, WorkstreamPieceId},
    work::projects::{self, Progress},
};

/// The most reads of GitHub at one time for one field.
const AT_ONE_TIME: usize = 8;

/// The port to GitHub, which the wiring fills. A test answers in its place.
#[async_trait]
pub trait Forge: Send + Sync {
    /// What GitHub says now of the pull request; `None` when it has none with this number.
    ///
    /// # Errors
    /// A K7 error with fixed words when GitHub cannot be read.
    async fn pull_request(
        &self,
        ctx: &Context<'_>,
        repository: RepositoryId,
        number: i32,
    ) -> Result<Option<Seen>>;

    /// Whether the repository has the issue; a pull request is not an issue.
    ///
    /// # Errors
    /// A K7 error with fixed words when GitHub cannot be read.
    async fn has_issue(
        &self,
        ctx: &Context<'_>,
        repository: RepositoryId,
        number: i32,
    ) -> Result<bool>;
}

/// The forge of the hub: GitHub through its App, in the read budget of the request (K-E1).
pub struct Github;

#[async_trait]
impl Forge for Github {
    async fn pull_request(
        &self,
        ctx: &Context<'_>,
        repository: RepositoryId,
        number: i32,
    ) -> Result<Option<Seen>> {
        let Ok(number) = u64::try_from(number) else {
            return Ok(None);
        };
        let progress = projects::linked_pull_request(ctx, repository, number).await?;
        Ok(progress.map(|progress| match progress {
            Progress::Open { clean } => Seen::Open { ready: clean },
            Progress::Closed => Seen::Closed,
            Progress::Merged {
                base,
                into_default,
                commit,
            } => Seen::Merged(Merged {
                base,
                into_default,
                commit,
            }),
        }))
    }

    async fn has_issue(
        &self,
        ctx: &Context<'_>,
        repository: RepositoryId,
        number: i32,
    ) -> Result<bool> {
        match u64::try_from(number) {
            Ok(number) => projects::issue_exists(ctx, repository, number).await,
            Err(_) => Ok(false),
        }
    }
}

/// The facts of a piece from its record and its threads. No code produces the other facts yet: a
/// goal, a need, a review, an empty start and the word of an agent stay at their defaults.
#[must_use]
pub(super) fn of(piece: &Piece, activity: &HashMap<Uuid, Activity>) -> Facts {
    let doing = |wanted: Activity| {
        let threads = piece.threads.iter();
        let count = threads.filter(|thread| activity.get(*thread) == Some(&wanted));
        u32::try_from(count.count()).unwrap_or(u32::MAX)
    };
    Facts {
        accepted: piece.standing == Standing::Accepted,
        dropped: piece.standing == Standing::Dropped,
        done_by_person: piece.standing == Standing::Done,
        pull_request: piece.pull_request.as_ref().and_then(Linked::fact),
        threads: Threads {
            started: u32::try_from(piece.threads.len()).unwrap_or(u32::MAX),
            working: doing(Activity::Works),
            asking: doing(Activity::Asks),
        },
        ..Facts::default()
    }
}

/// The notes of a piece: where its facts do not agree, and what the person changed. A finished piece
/// has none: nothing is left that a change could touch.
pub(super) fn notes(piece: &Piece, facts: &Facts, level: Level) -> Vec<Note> {
    if matches!(pieces::state(facts, level), State::Done | State::Dropped) {
        return Vec::new();
    }
    let decision = (piece.decision_changed).then_some(Note::DecisionChanged);
    let brief = (piece.brief_changed).then_some(Note::BriefChanged);
    let changed = decision.into_iter().chain(brief);
    pieces::note(facts, level)
        .into_iter()
        .chain(changed)
        .collect()
}

/// Whether the workstream waits for the person: an open question, a piece that waits, or a proposed
/// piece at a level where only the person accepts it.
pub(super) fn waits(workstream: &Workstream, activity: &HashMap<Uuid, Activity>) -> bool {
    let level = workstream.definition.level;
    let open = |piece: &Piece| match pieces::state(&of(piece, activity), level) {
        State::WaitsForYou(_) => true,
        State::Proposed => level != Level::FullAuto,
        _ => false,
    };
    workstream.course != Course::Finished
        && (workstream
            .decisions
            .iter()
            .any(|decision| decision.answer.is_none())
            || workstream.pieces.iter().any(open))
}

/// What each linked thread of the workstreams does now.
pub(super) async fn activity(
    db: impl PgExecutor<'_>,
    workstreams: &[Workstream],
) -> Result<HashMap<Uuid, Activity>, Error> {
    let threads: Vec<Uuid> = workstreams
        .iter()
        .flat_map(|workstream| &workstream.pieces)
        .flat_map(|piece| piece.threads.iter().copied())
        .collect();
    Ok(agent_threads::activity(db, &threads).await?)
}

/// One pull request to read again.
pub(super) struct Question {
    pub(super) of: WorkstreamId,
    pub(super) piece: WorkstreamPieceId,
    pub(super) repository: RepositoryId,
    pub(super) linked: Linked,
}

/// The pull requests of `workstream` whose end the hub did not see and that can still change its
/// record: none of a finished workstream, and none of a piece that the person dropped or finished.
pub(super) fn questions(workstream: &Workstream) -> impl Iterator<Item = Question> + '_ {
    let goes_on = workstream.course != Course::Finished;
    let pieces = workstream.pieces.iter().filter(move |piece| {
        goes_on && !matches!(piece.standing, Standing::Dropped | Standing::Done)
    });
    pieces.filter_map(|piece| {
        let linked = piece.pull_request.clone()?;
        linked.merged().is_none().then_some(Question {
            of: workstream.id,
            piece: piece.id,
            repository: piece.outline.repository?,
            linked,
        })
    })
}

/// Reads the pull requests whose end the hub did not see, and stores what it read. The oldest read
/// goes first, so one that is past the read budget of this request comes first in a later one. No
/// transaction is open while GitHub is read.
pub(super) async fn refresh(ctx: &Context<'_>, workstreams: &mut [Workstream]) -> Result<()> {
    let forge = schema_dependency::<Arc<dyn Forge>>(ctx)?;
    let mut questions: Vec<Question> = workstreams.iter().flat_map(questions).collect();
    questions.sort_by_key(|question| question.linked.seen_at);
    let answers: Vec<Result<Option<(WorkstreamId, Reading)>>> = stream::iter(questions)
        .map(|question| answer(ctx, forge.as_ref(), question))
        .buffer_unordered(AT_ONE_TIME)
        .collect()
        .await;
    let mut readings: HashMap<WorkstreamId, Vec<Reading>> = HashMap::new();
    for answer in answers {
        if let Some((of, reading)) = answer? {
            readings.entry(of).or_default().push(reading);
        }
    }
    for workstream in workstreams {
        if let Some(readings) = readings.remove(&workstream.id) {
            store_readings(ctx, workstream, &readings).await?;
        }
    }
    Ok(())
}

/// Stores the reads, and takes the workstream from the record again when a fact is new.
async fn store_readings(
    ctx: &Context<'_>,
    workstream: &mut Workstream,
    readings: &[Reading],
) -> Result<()> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let mut tx = begin(ctx).await?;
    let seen = links::see(&mut tx, workstream.id, readings, now).await;
    let seen = seen.map_err(to_graphql)?;
    commit(tx).await?;
    if let Some(seen) = seen {
        *workstream = seen;
    }
    Ok(())
}

/// The read; `None` when GitHub cannot be read. An answer that GitHub has no such pull request is a
/// read with no new fact: it keeps the last one.
async fn answer(
    ctx: &Context<'_>,
    forge: &dyn Forge,
    question: Question,
) -> Result<Option<(WorkstreamId, Reading)>> {
    let linked = question.linked;
    let read = forge.pull_request(ctx, question.repository, linked.number);
    let seen = match read.await {
        Ok(seen) => seen.filter(|seen| is_new(linked.seen.as_ref(), seen)),
        Err(error) if is_fault(&error) => return Err(error),
        Err(_unreadable) => return Ok(None),
    };
    let reading = Reading {
        piece: question.piece,
        before: linked.revision,
        seen,
    };
    Ok(Some((question.of, reading)))
}

/// Whether `now` says more than the stored fact. This read does not count the checks, so an open pull
/// request with a check that failed stays one until the hub reads its checks again.
fn is_new(stored: Option<&Seen>, now: &Seen) -> bool {
    let failed = stored == Some(&Seen::Failed) && *now == Seen::Open { ready: false };
    stored != Some(now) && !failed
}

/// Whether the hub itself failed, and not GitHub or the way to it: such an error is never hidden.
fn is_fault(error: &GraphQlError) -> bool {
    let code = (error.extensions.as_ref()).and_then(|extensions| extensions.get("code"));
    code.is_none_or(|code| *code == async_graphql::Value::from(ErrorCode::Internal.as_str()))
}
