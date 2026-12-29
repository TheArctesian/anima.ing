use proptest::prelude::*;

use super::super::{
    Level,
    pieces::{Facts, Missing, Need, Note, PullRequest, State, Threads, Wait, note, state},
};

const OPEN: Option<PullRequest> = Some(PullRequest::Open { ready: false });
const READY: Option<PullRequest> = Some(PullRequest::Open { ready: true });

fn threads(started: u32, working: u32, asking: u32) -> Threads {
    Threads {
        started,
        working,
        asking,
    }
}

#[test]
fn wks_006_a_piece_goes_from_proposed_to_done_by_facts() {
    let mut piece = Facts::default();
    let now = |piece: &Facts| state(piece, Level::FullAuto);
    assert_eq!(now(&piece), State::Proposed);
    piece.accepted = true;
    assert_eq!(now(&piece), State::Accepted);
    piece.threads = threads(1, 1, 0);
    assert_eq!(now(&piece), State::Working);
    piece.pull_request = OPEN;
    assert_eq!(now(&piece), State::Working, "its agent still works");
    piece.threads = threads(1, 0, 0);
    assert_eq!(now(&piece), State::InReview);
    piece.pull_request = Some(PullRequest::Merged);
    assert_eq!(now(&piece), State::Done);
}

#[test]
fn wks_019_a_ready_pull_request_waits_for_the_person_below_full_auto() {
    let piece = Facts {
        pull_request: READY,
        ..Facts::default()
    };
    for level in [Level::Propose, Level::Work] {
        assert_eq!(state(&piece, level), State::WaitsForYou(Wait::Merge));
    }
    assert_eq!(state(&piece, Level::FullAuto), State::InReview);
}

#[test]
fn wks_040_full_auto_stops_a_piece_only_in_the_named_cases() {
    let waits = |piece: Facts| state(&piece, Level::FullAuto);
    let busy = Facts {
        threads: threads(1, 1, 0),
        ..Facts::default()
    };
    for need in [Need::Access, Need::Decision, Need::OwnChecks] {
        let piece = Facts {
            needs: Some(need),
            ..busy
        };
        assert_eq!(waits(piece), State::WaitsForYou(Wait::Needs(need)));
    }
    let rounds = |review_rounds| {
        waits(Facts {
            review_rounds,
            ..busy
        })
    };
    assert_eq!(rounds(1), State::Working);
    assert_eq!(rounds(2), State::WaitsForYou(Wait::ReviewBlocks));
    let starts = |empty_starts| {
        waits(Facts {
            empty_starts,
            ..busy
        })
    };
    assert_eq!(starts(2), State::Working);
    assert_eq!(starts(3), State::WaitsForYou(Wait::NoResult));
}

#[test]
fn wks_007_the_word_of_an_agent_is_a_note_and_never_done() {
    let says = |pull_request| Facts {
        says_done: true,
        pull_request,
        threads: threads(1, 0, 0),
        ..Facts::default()
    };
    let read = |piece: Facts| {
        (
            state(&piece, Level::FullAuto),
            note(&piece, Level::FullAuto),
        )
    };
    let missing = |missing| Some(Note::SaysDone(missing));
    assert_eq!(
        read(says(None)),
        (State::Accepted, missing(Missing::Result))
    );
    assert_eq!(read(says(OPEN)), (State::InReview, missing(Missing::Merge)));
    assert_eq!(read(says(Some(PullRequest::Merged))), (State::Done, None));
}

#[test]
fn wks_031_an_agent_that_stopped_with_nothing_does_not_leave_the_piece_working() {
    let stopped = Facts {
        accepted: true,
        threads: threads(1, 0, 0),
        ..Facts::default()
    };
    let read = |piece: &Facts| (state(piece, Level::FullAuto), note(piece, Level::FullAuto));
    assert_eq!(read(&stopped), (State::Accepted, Some(Note::NothingToShow)));
    let closed = Facts {
        pull_request: Some(PullRequest::Closed),
        ..stopped
    };
    assert_eq!(read(&closed), (State::Accepted, Some(Note::NothingToShow)));
    let asks = Facts {
        threads: threads(1, 0, 1),
        ..stopped
    };
    assert_eq!(read(&asks), (State::WaitsForYou(Wait::Question), None));
}

#[test]
fn wks_006_a_merge_into_a_different_branch_finishes_nothing_and_is_not_nothing_to_show() {
    let elsewhere = Facts {
        accepted: true,
        pull_request: Some(PullRequest::MergedElsewhere),
        threads: threads(1, 0, 0),
        ..Facts::default()
    };
    for level in [Level::Propose, Level::Work, Level::FullAuto] {
        assert_eq!(state(&elsewhere, level), State::Accepted);
        assert_eq!(note(&elsewhere, level), None);
    }
}

#[test]
fn wks_006_the_person_drops_a_piece_also_after_a_merge() {
    let dropped = Facts {
        dropped: true,
        pull_request: Some(PullRequest::Merged),
        ..Facts::default()
    };
    assert_eq!(state(&dropped, Level::Work), State::Dropped);
}

fn facts() -> impl Strategy<Value = Facts> {
    let pull = prop_oneof![
        Just(None),
        any::<bool>().prop_map(|ready| Some(PullRequest::Open { ready })),
        Just(Some(PullRequest::Merged)),
        Just(Some(PullRequest::MergedElsewhere)),
        Just(Some(PullRequest::Closed)),
    ];
    let need = prop_oneof![
        Just(None),
        Just(Some(Need::Access)),
        Just(Some(Need::Decision)),
        Just(Some(Need::OwnChecks)),
    ];
    (
        any::<[bool; 6]>(),
        pull,
        need,
        (0..4_u32, 0..3_u32, 0..3_u32),
        (0..4_u32, 0..5_u32),
    )
        .prop_map(
            |(yes, pull_request, needs, (started, working, asking), counts)| Facts {
                accepted: yes[0],
                dropped: yes[1],
                done_by_person: yes[2],
                goal_reached: yes[3],
                landed: yes[4],
                says_done: yes[5],
                pull_request,
                needs,
                threads: threads(started, working, asking),
                review_rounds: counts.0,
                empty_starts: counts.1,
            },
        )
}

proptest! {
    /// Done always has a merge into the right branch, a reached goal, commits in the branch or the word of the person
    /// (Section 7 of the plan), at each level and whatever an agent says.
    #[test]
    fn wks_006_done_always_has_a_fact(piece in facts()) {
        let fact = piece.pull_request == Some(PullRequest::Merged)
            || piece.goal_reached
            || piece.landed
            || piece.done_by_person;
        let fact = fact && !piece.dropped;
        for level in [Level::Propose, Level::Work, Level::FullAuto] {
            prop_assert_eq!(state(&piece, level) == State::Done, fact);
            let quiet = Facts { says_done: false, ..piece };
            prop_assert_eq!(state(&piece, level), state(&quiet, level));
        }
    }
}
