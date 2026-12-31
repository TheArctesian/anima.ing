//! The end of a run on a node: of its launch, of its last turn, and whether that turn succeeded.

use crate::fleet::{
    agent_threads::LastTurn,
    bots::{runs::choice, schedule::Node},
};

pub(super) fn last_turn(state: &str, outcome: Option<&str>) -> LastTurn {
    LastTurn {
        state: state.to_owned(),
        outcome: outcome.map(str::to_owned),
        end: None,
        work_after: false,
        child_works: false,
    }
}

#[test]
fn thr_265_a_run_on_a_node_is_over_when_its_last_turn_ended_and_nothing_is_open() {
    for outcome in ["completed", "interrupted", "failed"] {
        assert!(choice::over(&last_turn("idle", Some(outcome))), "{outcome}");
        for state in ["starting", "working", "needs_you", "unknown"] {
            let open = last_turn(state, Some(outcome));
            assert!(!choice::over(&open), "{open:?}");
        }
    }
    assert!(
        !choice::over(&last_turn("idle", None)),
        "no first prompt yet"
    );
    let ended = last_turn("idle", Some("completed"));
    let next = LastTurn {
        work_after: true,
        ..ended.clone()
    };
    let parent = LastTurn {
        child_works: true,
        ..ended
    };
    assert!(!choice::over(&next) && !choice::over(&parent));
    let gone = LastTurn {
        state: "stopped".to_owned(),
        ..parent
    };
    assert!(choice::over(&gone), "a program that ended takes no report");
    assert!(choice::over(&last_turn("stopped", None)));
}

#[test]
fn thr_270_only_a_last_turn_that_completed_succeeded() {
    assert!(choice::succeeded(&last_turn("idle", Some("completed"))));
    assert!(choice::succeeded(&last_turn("stopped", Some("completed"))));
    for outcome in [None, Some("interrupted"), Some("failed")] {
        assert!(
            !choice::succeeded(&last_turn("idle", outcome)),
            "{outcome:?}"
        );
    }
    let stopped_in_the_next = LastTurn {
        work_after: true,
        ..last_turn("stopped", Some("completed"))
    };
    assert!(!choice::succeeded(&stopped_in_the_next));
}

#[test]
fn k10_6_5_a_launch_on_a_node_ends_when_it_failed_or_its_thread_ended() {
    assert!(!choice::ended_on_node("queued", "waiting"));
    assert!(!choice::ended_on_node("started", "bound"));
    for state in ["refused", "failed", "stopped", "expired", "retired"] {
        assert!(choice::ended_on_node(state, "waiting"), "{state}");
    }
    assert!(choice::ended_on_node("started", "unavailable"));
    let down = Node {
        up: false,
        takes_work: Some(true),
        threads_here: Some(true),
        silent_since: None,
    };
    let off = Node {
        up: true,
        takes_work: Some(false),
        threads_here: Some(true),
        silent_since: None,
    };
    let on = Node {
        up: true,
        takes_work: Some(true),
        threads_here: Some(true),
        silent_since: None,
    };
    assert!(!choice::node_takes(down) && !choice::node_takes(off) && choice::node_takes(on));
}
