//! Which calls of the lead a workstream permits (WKS-014, WKS-015, WKS-017).

mod calls;
mod news;
mod reading;
mod starting;

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    ids::{WorkstreamDecisionId, WorkstreamId, WorkstreamPieceId},
    work::workstreams::{
        Level,
        lead::{
            PROPOSED_MAX, QUESTIONS_MAX, Refused,
            calls::{Call, parse},
            moved, refusal,
        },
        model::{
            Brief, Course, Decision, Definition, Linked, Outline, Piece, Standing, Workstream,
        },
    },
};

const LEVELS: [Level; 3] = [Level::Propose, Level::Work, Level::FullAuto];
const FOREIGN: u128 = 999;

fn piece_id(number: u128) -> WorkstreamPieceId {
    WorkstreamPieceId::from(Uuid::from_u128(number))
}

fn text_id(number: u128) -> String {
    Uuid::from_u128(number).to_string()
}

fn piece(number: u128, standing: Standing) -> Piece {
    Piece {
        id: piece_id(number),
        outline: Outline {
            title: "Move the invoices".to_owned(),
            description: String::new(),
            finish_line: String::new(),
            repository: None,
            waits_for: Vec::new(),
        },
        standing,
        serves: None,
        by_lead: false,
        threads: Vec::new(),
        issue: None,
        pull_request: None,
        decision_changed: false,
        brief_changed: false,
        drop_proposed: None,
        changed_at: DateTime::<Utc>::UNIX_EPOCH,
    }
}

fn question(number: u128, answer: Option<&str>) -> Decision {
    Decision {
        id: WorkstreamDecisionId::from(Uuid::from_u128(number)),
        revision: 1,
        question: "Which one?".to_owned(),
        options: vec!["A".to_owned(), "B".to_owned()],
        recommendation: None,
        answer: answer.map(str::to_owned),
        reason: None,
        by_lead: false,
        pieces: Vec::new(),
        asked_at: DateTime::<Utc>::UNIX_EPOCH,
        decided_at: None,
    }
}

/// Piece 1 is accepted, 2 is proposed, 3 is dropped and 4 is done.
fn workstream(level: Level, course: Course) -> Workstream {
    Workstream {
        id: WorkstreamId::from(Uuid::from_u128(100)),
        revision: 1,
        course,
        definition: Definition {
            name: "Billing".to_owned(),
            level,
            brief: Brief::default(),
            projects: Vec::new(),
            lead: None,
            merges: Vec::new(),
            at_once: 2,
            review: true,
            merges_own_checks: false,
            reads_everyone: false,
        },
        pieces: vec![
            piece(1, Standing::Accepted),
            piece(2, Standing::Proposed),
            piece(3, Standing::Dropped),
            piece(4, Standing::Done),
        ],
        decisions: Vec::new(),
        summary: None,
        created_at: DateTime::<Utc>::UNIX_EPOCH,
        changed_at: DateTime::<Utc>::UNIX_EPOCH,
    }
}

/// One good call of each tool, with each argument, that names `piece`.
fn each_call(piece: u128) -> Vec<(&'static str, Value)> {
    let piece = text_id(piece);
    vec![
        ("anima_workstream_read", json!({})),
        (
            "anima_workstream_piece_propose",
            json!({
                "key": "invoices", "title": "Move the invoices", "serves": "The purpose.",
                "description": "All of them.", "finishLine": "The tests pass.",
                "repositoryId": text_id(50), "waitsFor": [piece],
            }),
        ),
        (
            "anima_workstream_piece_move",
            json!({ "piece": piece, "after": text_id(2) }),
        ),
        (
            "anima_workstream_piece_propose_drop",
            json!({ "piece": piece, "reason": "A different piece does it." }),
        ),
        (
            "anima_workstream_question_ask",
            json!({
                "key": "currency", "question": "Which currency?", "options": ["EUR", "USD"],
                "recommendation": "EUR, as today.", "pieces": [piece],
            }),
        ),
        (
            "anima_workstream_summary_write",
            json!({ "text": "Two pieces are done." }),
        ),
        (
            "anima_workstream_start_piece",
            json!({ "key": "start-1", "piece": piece, "needs": "linux" }),
        ),
    ]
}

fn read((name, arguments): (&str, Value)) -> Call {
    parse(name, Some(arguments)).expect("a good call")
}

#[test]
fn wks_015_each_level_permits_each_tool_that_only_proposes() {
    for level in LEVELS {
        for course in [Course::Active, Course::Paused] {
            for call in each_call(1) {
                let permitted = refusal(&workstream(level, course), &read(call.clone()));
                assert_eq!(permitted, None, "{level:?} {course:?} {}", call.0);
            }
        }
    }
}

#[test]
fn wks_001_a_finished_workstream_is_only_read() {
    let finished = workstream(Level::FullAuto, Course::Finished);
    for call in each_call(1) {
        let expected = (call.0 != "anima_workstream_read").then_some(Refused::Finished);
        assert_eq!(
            refusal(&finished, &read(call.clone())),
            expected,
            "{}",
            call.0
        );
    }
}

#[test]
fn wks_014_a_piece_of_a_different_workstream_is_refused() {
    let own = workstream(Level::FullAuto, Course::Active);
    for call in each_call(FOREIGN) {
        let names_one = call.1.to_string().contains(&text_id(FOREIGN));
        let expected = names_one.then_some(Refused::NoPiece);
        assert_eq!(refusal(&own, &read(call.clone())), expected, "{}", call.0);
    }
    let after = json!({ "piece": text_id(1), "after": text_id(FOREIGN) });
    let call = read(("anima_workstream_piece_move", after));
    assert_eq!(refusal(&own, &call), Some(Refused::NoPiece));
}

#[test]
fn wks_014_a_piece_that_ended_cannot_be_proposed_for_a_drop() {
    let mut own = workstream(Level::Propose, Course::Active);
    let mut merged = piece(5, Standing::Accepted);
    merged.pull_request = Some(Linked {
        number: 7,
        seen: None,
        finishes: true,
        revision: 1,
        seen_at: None,
    });
    own.pieces.push(merged);
    let drop = |number| {
        let arguments = json!({ "piece": text_id(number), "reason": "Not needed." });
        refusal(
            &own,
            &read(("anima_workstream_piece_propose_drop", arguments)),
        )
    };
    let ended = Some(Refused::PieceEnded);
    assert_eq!([1, 2, 3, 4, 5].map(drop), [None, None, ended, ended, ended]);
}

#[test]
fn wks_014_a_lead_that_repeats_itself_cannot_fill_the_workstream() {
    let mut own = workstream(Level::FullAuto, Course::Active);
    let [_, propose, _, _, ask, _, _] = <[_; 7]>::try_from(each_call(1)).unwrap().map(read);
    own.pieces = vec![piece(1, Standing::Accepted)];
    own.pieces
        .extend((2..=PROPOSED_MAX as u128).map(|id| piece(id, Standing::Proposed)));
    own.decisions = vec![question(1, Some("A"))];
    own.decisions
        .extend((2..=QUESTIONS_MAX as u128).map(|id| question(id, None)));
    assert_eq!(refusal(&own, &propose), None);
    assert_eq!(refusal(&own, &ask), None);
    own.pieces.push(piece(400, Standing::Proposed));
    own.decisions.push(question(400, None));
    assert_eq!(refusal(&own, &propose), Some(Refused::ManyProposed));
    assert_eq!(refusal(&own, &ask), Some(Refused::ManyQuestions));
}

#[test]
fn wks_008_a_move_keeps_each_piece_one_time() {
    let order = [1, 2, 3, 4].map(piece_id);
    let after = |piece, after: Option<u128>| moved(&order, piece_id(piece), after.map(piece_id));
    assert_eq!(after(3, None), [3, 1, 2, 4].map(piece_id));
    assert_eq!(after(1, Some(3)), [2, 3, 1, 4].map(piece_id));
    assert_eq!(after(1, Some(4)), [2, 3, 4, 1].map(piece_id));
    assert_eq!(after(2, Some(1)), order);
}
