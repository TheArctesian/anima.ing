//! What a change of a workstream leaves behind: one audit entry and one event, in the transaction
//! of the change (LOG-004, LOG-005). An entry holds IDs, levels, states, branches and the names of
//! fields. It never holds a name, a title, a brief, a question, an answer or a reason (LOG-007).
//! Pure.

use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::Stopped;
use super::model::{Course, Decision, Definition, Link, Piece, Standing, Workstream};
use crate::{
    fleet::events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    ids::{DeviceId, WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
};

fn entry(id: WorkstreamId, action: (AuditAction, &str), did: &str, change: Value) -> TrailEntry {
    let mut change = change;
    if let Value::Object(fields) = &mut change {
        fields.insert("action".to_owned(), json!(action.1));
        fields.insert("workstreamId".to_owned(), json!(id.to_string()));
    }
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message: format!("Workstream {id}: {did}."),
        action: action.0,
        target: AuditTarget::Workstream(id),
        change,
    }
}

fn ids<T: ToString>(ids: &[T]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}

/// The fields of a definition that an entry may hold: none is a text of the person.
fn fields(definition: &Definition) -> Map<String, Value> {
    let merges: Vec<Value> = (definition.merges.iter())
        .map(|merge| {
            json!({
                "repositoryId": merge.repository.to_string(),
                "branch": merge.branch,
                "method": format!("{:?}", merge.method).to_lowercase(),
                "ownProcedure": merge.own_procedure,
            })
        })
        .collect();
    let Value::Object(fields) = json!({
        "level": definition.level.as_str(),
        "projectIds": ids(&definition.projects),
        "leadBotId": definition.lead.map(|lead| lead.to_string()),
        "merges": merges,
        "atOnce": definition.at_once,
        "review": definition.review,
        "mergesOwnChecks": definition.merges_own_checks,
        "readsEveryone": definition.reads_everyone,
    }) else {
        unreachable!("a JSON object literal");
    };
    fields
}

/// `workstream.make`.
#[must_use]
pub fn made(workstream: &Workstream) -> TrailEntry {
    let change = Value::Object(fields(&workstream.definition));
    let action = (AuditAction::Create, "workstream.make");
    entry(workstream.id, action, "made", change)
}

/// `workstream.change`: the names of the changed fields, and the new values of each field that is
/// not a text of the person.
#[must_use]
pub fn changed(before: &Workstream, after: &Workstream) -> TrailEntry {
    let (old, new) = (&before.definition, &after.definition);
    let mut change = fields(new);
    let known = fields(old);
    let mut names: Vec<String> = (change.iter())
        .filter(|(field, value)| known.get(*field) != Some(*value))
        .map(|(field, _)| field.clone())
        .collect();
    let texts = [
        ("name", old.name != new.name),
        ("brief.purpose", old.brief.purpose != new.brief.purpose),
        (
            "brief.notPartOfIt",
            old.brief.not_part_of_it != new.brief.not_part_of_it,
        ),
        (
            "brief.finishedWhen",
            old.brief.finished_when != new.brief.finished_when,
        ),
        (
            "brief.openQuestions",
            old.brief.open_questions != new.brief.open_questions,
        ),
    ];
    names.extend(
        (texts.iter())
            .filter(|(_, differs)| *differs)
            .map(|(name, _)| (*name).to_owned()),
    );
    names.sort_unstable();
    change.insert("changed".to_owned(), json!(names));
    change.insert("revision".to_owned(), json!(after.revision));
    let action = (AuditAction::Update, "workstream.change");
    entry(after.id, action, "changed", Value::Object(change))
}

/// `workstream.state`: active, paused or finished.
#[must_use]
pub fn state_set(workstream: &Workstream) -> TrailEntry {
    let (action, did) = match workstream.course {
        Course::Active => (AuditAction::Resume, "active"),
        Course::Paused => (AuditAction::Pause, "paused"),
        Course::Finished => (AuditAction::End, "finished"),
    };
    let change = json!({ "state": workstream.course.as_str(), "revision": workstream.revision });
    entry(workstream.id, (action, "workstream.state"), did, change)
}

/// `workstream.stop`: the threads whose computer has the stop, the ones that wait for their computer, and
/// the ones that the hub cannot stop.
#[must_use]
pub fn stopped(stop: &Stopped) -> TrailEntry {
    let change = json!({
        "state": stop.workstream.course.as_str(),
        "revision": stop.workstream.revision,
        "stopped": ids(&stop.stopped),
        "waiting": ids(&stop.waiting),
        "notStopped": ids(&stop.not_stopped),
    });
    let action = (AuditAction::End, "workstream.stop");
    entry(stop.workstream.id, action, "everything stopped", change)
}

/// `workstream.delete`: how many pieces and decisions went with it.
#[must_use]
pub fn deleted(workstream: &Workstream) -> TrailEntry {
    let change = json!({
        "pieces": workstream.pieces.len(),
        "decisions": workstream.decisions.len(),
    });
    let action = (AuditAction::Delete, "workstream.delete");
    entry(workstream.id, action, "deleted", change)
}

/// `workstream.piece.add`.
#[must_use]
pub fn piece_added(of: WorkstreamId, piece: &Piece) -> TrailEntry {
    let change = json!({
        "pieceId": piece.id.to_string(),
        "repositoryId": piece.outline.repository.map(|id| id.to_string()),
        "waitsFor": ids(&piece.outline.waits_for),
    });
    let action = (AuditAction::Create, "workstream.piece.add");
    entry(of, action, "piece added", change)
}

/// `workstream.piece.decide`: accepted, dropped or done.
#[must_use]
pub fn piece_decided(of: WorkstreamId, piece: &Piece) -> TrailEntry {
    let action = match piece.standing {
        Standing::Accepted | Standing::Proposed => AuditAction::Accept,
        Standing::Dropped | Standing::Done => AuditAction::End,
    };
    let change = json!({ "pieceId": piece.id.to_string(), "decision": piece.standing.as_str() });
    let action = (action, "workstream.piece.decide");
    entry(of, action, "piece decided", change)
}

/// `workstream.piece.order`: the pieces in their new order.
#[must_use]
pub fn ordered(workstream: &Workstream) -> TrailEntry {
    let pieces: Vec<_> = workstream.pieces.iter().map(|piece| piece.id).collect();
    let change = json!({ "pieces": ids(&pieces), "revision": workstream.revision });
    let action = (AuditAction::Update, "workstream.piece.order");
    entry(workstream.id, action, "pieces ordered", change)
}

/// `workstream.piece.link`: the thread, or the number on GitHub.
#[must_use]
pub fn linked(of: WorkstreamId, piece: &Piece, link: &Link) -> TrailEntry {
    let (field, value) = match link {
        Link::Thread(thread) => ("threadId", json!(thread.to_string())),
        Link::Issue(number) => ("issueNumber", json!(number)),
        Link::PullRequest(found) => ("pullRequestNumber", json!(found.number)),
    };
    let change = json!({
        "pieceId": piece.id.to_string(),
        "repositoryId": piece.outline.repository.map(|id| id.to_string()),
        field: value,
    });
    let action = (AuditAction::Update, "workstream.piece.link");
    entry(of, action, "piece linked", change)
}

/// `workstream.question.decide`: the decision and the pieces that use it, never the words.
#[must_use]
pub fn question_decided(of: WorkstreamId, decision: &Decision) -> TrailEntry {
    let change = json!({
        "decisionId": decision.id.to_string(),
        "revision": decision.revision,
        "pieces": ids(&decision.pieces),
    });
    let action = (AuditAction::Accept, "workstream.question.decide");
    entry(of, action, "question decided", change)
}

/// An entry of a call of the lead, with the run that made it.
fn by_lead(run: Uuid, mut entry: TrailEntry) -> TrailEntry {
    if let Value::Object(fields) = &mut entry.change {
        fields.insert("runId".to_owned(), json!(run.to_string()));
    }
    entry
}

/// `workstream.piece.propose`.
#[must_use]
pub fn piece_proposed(run: Uuid, of: WorkstreamId, piece: &Piece) -> TrailEntry {
    let change = json!({
        "pieceId": piece.id.to_string(),
        "repositoryId": piece.outline.repository.map(|id| id.to_string()),
        "waitsFor": ids(&piece.outline.waits_for),
    });
    let action = (AuditAction::Create, "workstream.piece.propose");
    by_lead(run, entry(of, action, "piece proposed by the lead", change))
}

/// `workstream.piece.start`: the piece, the launch of its agent and the computer that the hub picked.
#[must_use]
pub fn piece_started(
    run: Uuid,
    of: WorkstreamId,
    (piece, launch, device): (WorkstreamPieceId, Uuid, DeviceId),
) -> TrailEntry {
    let change = json!({
        "pieceId": piece.to_string(),
        "launchId": launch.to_string(),
        "deviceId": device.to_string(),
    });
    let action = (AuditAction::Start, "workstream.piece.start");
    by_lead(run, entry(of, action, "piece started by the lead", change))
}

/// `workstream.lead.tell`: that the person wrote to the lead, never the text.
#[must_use]
pub fn lead_told(of: WorkstreamId, message: Uuid) -> TrailEntry {
    let change = json!({ "messageId": message.to_string() });
    let action = (AuditAction::Create, "workstream.lead.tell");
    entry(of, action, "message to the lead", change)
}

/// `workstream.piece.order`, of the lead.
#[must_use]
pub fn piece_moved(run: Uuid, workstream: &Workstream) -> TrailEntry {
    by_lead(run, ordered(workstream))
}

/// `workstream.piece.propose_drop`: the piece, never the reason.
#[must_use]
pub fn drop_proposed(run: Uuid, of: WorkstreamId, piece: WorkstreamPieceId) -> TrailEntry {
    let change = json!({ "pieceId": piece.to_string() });
    let action = (AuditAction::Update, "workstream.piece.propose_drop");
    by_lead(run, entry(of, action, "drop of a piece proposed", change))
}

/// `workstream.question.ask`: the question and the pieces that wait for it, never the words.
#[must_use]
pub fn question_asked(
    run: Uuid,
    of: WorkstreamId,
    (question, pieces): (WorkstreamDecisionId, &[WorkstreamPieceId]),
) -> TrailEntry {
    let change = json!({ "decisionId": question.to_string(), "pieces": ids(pieces) });
    let action = (AuditAction::Create, "workstream.question.ask");
    by_lead(run, entry(of, action, "question asked by the lead", change))
}

/// `workstream.summary.write`.
#[must_use]
pub fn summarised(run: Uuid, of: WorkstreamId) -> TrailEntry {
    let action = (AuditAction::Update, "workstream.summary.write");
    by_lead(run, entry(of, action, "summary written", json!({})))
}
