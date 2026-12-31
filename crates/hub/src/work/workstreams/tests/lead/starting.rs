//! When the lead can start a piece (WKS-009, WKS-040, WKS-051).

use std::collections::HashMap;

use uuid::Uuid;

use super::{piece, piece_id, workstream};
use crate::{
    fleet::agent_threads::Activity,
    ids::RepositoryId,
    work::workstreams::{
        Level,
        lead::starting::{NotNow, refusal},
        model::{Course, Linked, Seen, Standing, Workstream},
        store::PieceStart,
    },
};

/// Piece 1 can start: it is accepted and has a repository.
fn ready(level: Level) -> Workstream {
    let mut of = workstream(level, Course::Active);
    of.pieces[0].outline.repository = Some(RepositoryId::from(Uuid::from_u128(50)));
    of
}

fn threads(of: &mut Workstream, piece: usize, count: u128) {
    let first = 700 + 10 * piece as u128;
    of.pieces[piece].threads = (first..first + count).map(Uuid::from_u128).collect();
}

/// What the hub says to the start of piece 1 when each thread of the workstream does `does`.
fn said(of: &Workstream, does: Activity, starts: &[PieceStart]) -> Option<NotNow> {
    let threads = of.pieces.iter().flat_map(|piece| piece.threads.clone());
    let activity: HashMap<_, _> = threads.map(|thread| (thread, does)).collect();
    refusal(of, &of.pieces[0], (&activity, starts, 0))
}

fn waits(piece: u128) -> PieceStart {
    PieceStart {
        launch: Uuid::from_u128(5),
        piece: piece_id(piece),
        started_at: chrono::DateTime::UNIX_EPOCH,
        failed: false,
    }
}

#[test]
fn wks_051_the_level_and_the_word_of_the_person_decide() {
    for level in [Level::Work, Level::FullAuto] {
        assert_eq!(said(&ready(level), Activity::Rests, &[]), None);
        let mut proposed = ready(level);
        proposed.pieces[0].standing = Standing::Proposed;
        assert_eq!(
            said(&proposed, Activity::Rests, &[]),
            Some(NotNow::NotAccepted)
        );
    }
    let only = ready(Level::Propose);
    assert_eq!(said(&only, Activity::Rests, &[]), Some(NotNow::Level));
    for course in [Course::Paused, Course::Finished] {
        let mut of = ready(Level::FullAuto);
        of.course = course;
        assert_eq!(said(&of, Activity::Rests, &[]), Some(NotNow::NotActive));
    }
}

#[test]
fn wks_051_a_piece_starts_one_time_until_its_agent_stops() {
    let mut of = ready(Level::Work);
    assert_eq!(said(&of, Activity::Rests, &[waits(1)]), Some(NotNow::Busy));
    let failed = PieceStart {
        failed: true,
        ..waits(1)
    };
    assert_eq!(said(&of, Activity::Rests, &[failed]), None);
    threads(&mut of, 0, 1);
    assert_eq!(said(&of, Activity::Works, &[]), Some(NotNow::Busy));
    assert_eq!(said(&of, Activity::Asks, &[]), Some(NotNow::Busy));
    assert_eq!(said(&of, Activity::Rests, &[]), None);
    let removed = |failed| refusal(&of, &of.pieces[0], (&HashMap::new(), &[], failed));
    assert_eq!(removed(0), None, "its computer was removed");
    assert_eq!(removed(1), None);
    assert_eq!(
        removed(2),
        Some(NotNow::NoResult),
        "a start that failed counts"
    );
    threads(&mut of, 0, 3);
    assert_eq!(said(&of, Activity::Rests, &[]), Some(NotNow::NoResult));
}

#[test]
fn wks_051_an_open_pull_request_a_missing_repository_and_an_open_piece_before_it_hold_it() {
    let mut of = ready(Level::Work);
    of.pieces[0].pull_request = Some(Linked {
        number: 7,
        revision: 1,
        seen: Some(Seen::Failed),
        seen_at: None,
        finishes: false,
    });
    assert_eq!(said(&of, Activity::Rests, &[]), Some(NotNow::Busy));
    let bare = workstream(Level::Work, Course::Active);
    assert_eq!(
        said(&bare, Activity::Rests, &[]),
        Some(NotNow::NoRepository)
    );
    for (before, held) in [(2, Some(NotNow::Waits)), (3, None), (4, None)] {
        let mut of = ready(Level::Work);
        of.pieces[0].outline.waits_for = vec![piece_id(before)];
        assert_eq!(
            said(&of, Activity::Rests, &[]),
            held,
            "after piece {before}"
        );
    }
}

#[test]
fn wks_009_only_as_many_pieces_run_as_the_person_permits() {
    let mut of = ready(Level::Work);
    of.pieces.push(piece(5, Standing::Accepted));
    of.pieces.push(piece(6, Standing::Accepted));
    threads(&mut of, 4, 1);
    assert_eq!(said(&of, Activity::Works, &[]), None, "one of two runs");
    assert_eq!(said(&of, Activity::Works, &[waits(6)]), Some(NotNow::Full));
}
