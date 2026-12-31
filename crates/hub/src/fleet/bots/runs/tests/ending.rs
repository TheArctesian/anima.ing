//! THR-296 (task TH234): the reason and the result of a run from the facts of its end.

use proptest::prelude::*;

use super::node::last_turn;
use crate::fleet::{
    agent_threads::LastTurn,
    bots::{
        model::{
            RunReason::{self, *},
            RunResult,
        },
        runs::ending::{Facts, reason},
    },
};

const MIGRATION: &str = include_str!("../../../../../migrations/1114_bots_sign_in_refused.sql");

fn runner(outcome: &str, cause: Option<&str>) -> RunReason {
    reason(Facts::RunnerEnded { outcome, cause })
}

fn node(state: &str, cause: Option<&str>, turn: Option<&LastTurn>) -> RunReason {
    reason(Facts::NodeEnded { state, cause, turn })
}

#[test]
fn thr_296_a_refused_start_keeps_the_cause_that_the_hub_knows() {
    let cases = [
        (Some("slots_full"), SlotsFull),
        (Some("egress_open"), EgressOpen),
        (Some("too_small"), TooSmall),
        (Some("a_new_cause"), RunnerRefused),
        (None, RunnerRefused),
    ];
    for (cause, expected) in cases {
        assert_eq!(reason(Facts::RunnerRefused(cause)), expected, "{cause:?}");
        assert_eq!(runner("refused", cause), expected, "{cause:?}");
        assert_eq!(expected.result(), RunResult::Refused);
    }
}

#[test]
fn thr_296_the_end_of_the_runner_gives_the_result() {
    use RunResult::{Failed, Lost, NotKnown, Stopped, Succeeded};
    let cases = [
        ("succeeded", None, Completed, Succeeded),
        ("failed", Some("step_failed"), StepFailed, Failed),
        ("failed", Some("isolation_failed"), IsolationFailed, Failed),
        ("failed", Some("secret_failed"), SecretFailed, Failed),
        ("failed", Some("workspace_failed"), WorkspaceFailed, Failed),
        ("failed", Some("program_mismatch"), ProgramMismatch, Failed),
        ("failed", Some("sign_in_refused"), SignInRefused, Failed),
        ("failed", Some("bot_stopped"), OtherFailure, Failed),
        ("failed", Some("a_new_cause"), OtherFailure, Failed),
        ("failed", None, OtherFailure, Failed),
        ("stopped", Some("timed_out"), TimedOut, Failed),
        ("stopped", Some("limit_seconds"), TimedOut, Failed),
        ("stopped", Some("limit_disk"), LimitDisk, Failed),
        ("stopped", Some("buffer_full"), BufferFull, Failed),
        ("stopped", Some("sign_in_removed"), SignInRemoved, Failed),
        ("stopped", Some("bot_stopped"), BotStopped, Stopped),
        ("stopped", Some("operator"), Operator, Stopped),
        ("stopped", Some("orphan"), Orphan, Lost),
        ("failed", Some("orphan"), Orphan, Lost),
        ("stopped", Some("update"), Update, Lost),
        ("stopped", Some("lost"), RunnerLost, Lost),
        ("stopped", Some("expired"), NotFollowed, Lost),
        ("stopped", Some("a_new_cause"), UnknownStop, NotKnown),
        ("stopped", None, UnknownStop, NotKnown),
        ("idle", None, UnknownOutcome, NotKnown),
        ("Succeeded", None, UnknownOutcome, NotKnown),
        (
            "a_new_outcome",
            Some("step_failed"),
            UnknownOutcome,
            NotKnown,
        ),
    ];
    for (outcome, cause, expected, result) in cases {
        let ended = runner(outcome, cause);
        assert_eq!(
            (ended, ended.result()),
            (expected, result),
            "{outcome} {cause:?}"
        );
    }
}

#[test]
fn thr_296_a_run_on_a_node_takes_its_result_from_the_last_turn_and_not_from_the_launch() {
    let next = LastTurn {
        work_after: true,
        ..last_turn("stopped", Some("completed"))
    };
    let ended = Some("thread_ended");
    let gone = Some("device_unavailable");
    let cases = [
        (last_turn("idle", Some("completed")), None, Completed),
        (last_turn("idle", Some("completed")), ended, Completed),
        (last_turn("working", Some("completed")), gone, Completed),
        (last_turn("idle", Some("failed")), None, TurnFailed),
        (last_turn("idle", Some("failed")), ended, TurnFailed),
        (last_turn("idle", Some("interrupted")), None, Interrupted),
        (last_turn("idle", Some("interrupted")), ended, ThreadEnded),
        (
            last_turn("idle", Some("a_new_outcome")),
            None,
            UnknownOutcome,
        ),
        (last_turn("stopped", None), None, TurnNotEnded),
        (last_turn("stopped", None), ended, ThreadEnded),
        (last_turn("working", None), gone, NodeUnavailable),
        (next.clone(), None, TurnNotEnded),
        (next, ended, ThreadEnded),
    ];
    for (turn, cause, expected) in cases {
        for state in ["started", "retired"] {
            let found = node(state, cause, Some(&turn));
            assert_eq!(found, expected, "{state} {cause:?} {turn:?}");
        }
    }
    for not_known in [
        Interrupted,
        TurnNotEnded,
        UnknownOutcome,
        NoTurn,
        NotShared,
        NotRecorded,
    ] {
        assert_eq!(not_known.result(), RunResult::NotKnown);
    }
    assert_eq!(ThreadEnded.result(), RunResult::Stopped);
    assert_eq!(TurnFailed.result(), RunResult::Failed);
}

#[test]
fn thr_296_the_end_of_the_program_counts_only_when_its_last_turn_did_not_end() {
    let program = |outcome, end: &str| LastTurn {
        end: Some(end.to_owned()),
        ..last_turn("stopped", outcome)
    };
    let cases = [
        ("error", ProgramFailed, RunResult::Failed),
        ("killed", ProgramKilled, RunResult::Failed),
        ("asked", ThreadEnded, RunResult::Stopped),
        ("finished", TurnNotEnded, RunResult::NotKnown),
        ("a_new_word", TurnNotEnded, RunResult::NotKnown),
    ];
    for (end, expected, result) in cases {
        let found = node("started", None, Some(&program(None, end)));
        assert_eq!((found, found.result()), (expected, result), "{end}");
        let done = node("started", None, Some(&program(Some("completed"), end)));
        assert_eq!(done, Completed, "{end}");
        let by_the_person = node("started", Some("thread_ended"), Some(&program(None, end)));
        assert_eq!(by_the_person, ThreadEnded, "{end}");
    }
    let asked = node(
        "started",
        None,
        Some(&program(Some("interrupted"), "asked")),
    );
    assert_eq!(asked, ThreadEnded);
}

#[test]
fn thr_296_a_launch_with_no_turn_says_what_its_receipt_shows() {
    use RunResult::{Failed, Lost, NotKnown, Refused, Stopped};
    let cases = [
        ("refused", Some("refused"), NodeRefused, Refused),
        ("refused", Some("target_unavailable"), NodeRefused, Refused),
        ("retired", Some("WORK_OFF"), NodeRefused, Refused),
        ("retired", Some("LAUNCH_CONFLICT"), NodeRefused, Refused),
        ("failed", Some("failed"), StartFailed, Failed),
        ("retired", Some("failed"), StartFailed, Failed),
        ("expired", Some("expired"), NotStarted, Refused),
        ("retired", Some("expired"), NotStarted, Refused),
        ("stopped", Some("stopped"), NotStarted, Refused),
        ("queued", Some("device_unavailable"), NotStarted, Refused),
        ("started", Some("thread_ended"), ThreadEnded, Stopped),
        ("started", Some("sharing_withdrawn"), NotShared, NotKnown),
        ("started", Some("publication_timeout"), NotShared, NotKnown),
        ("started", Some("device_unavailable"), NodeUnavailable, Lost),
        ("started", Some("a_new_cause"), NoTurn, NotKnown),
        ("started", None, NoTurn, NotKnown),
    ];
    for (state, cause, expected, result) in cases {
        let ended = node(state, cause, None);
        assert_eq!(
            (ended, ended.result()),
            (expected, result),
            "{state} {cause:?}"
        );
    }
}

/// The check of the table takes each word of the hub, and no other.
#[test]
fn thr_296_the_table_takes_exactly_the_reasons_of_the_hub() {
    let listed = MIGRATION
        .split_once("check (reason in (")
        .and_then(|(_, rest)| rest.split_once("))"))
        .expect("the check of the reasons")
        .0;
    let mut allowed: Vec<&str> = listed.split('\'').skip(1).step_by(2).collect();
    let mut known: Vec<&str> = RunReason::ALL
        .iter()
        .map(|reason| reason.as_str())
        .collect();
    allowed.sort_unstable();
    known.sort_unstable();
    assert_eq!(allowed, known);
}

fn word() -> impl Strategy<Value = String> {
    let known = [
        "succeeded",
        "completed",
        "failed",
        "interrupted",
        "stopped",
        "refused",
        "expired",
        "retired",
        "started",
        "queued",
        "idle",
        "working",
        "thread_ended",
        "bot_stopped",
        "operator",
        "orphan",
        "sharing_withdrawn",
        "device_unavailable",
        "",
    ];
    prop_oneof![
        prop::sample::select(known.to_vec()).prop_map(str::to_owned),
        "[a-zA-Z_ ]{0,12}",
    ]
}

proptest! {
    /// Whatever the words are, a run succeeded only when its last fact says so, and is Stopped only
    /// when a command of a person is in the facts.
    #[test]
    fn thr_296_only_a_last_fact_that_completed_succeeds(
        (outcome, state) in (word(), word()),
        cause in prop::option::of(word()),
        turn in prop::option::of((
            (word(), prop::option::of(word())),
            prop::option::of(prop_oneof![Just("asked".to_owned()), Just("error".to_owned()), word()]),
            any::<bool>(), any::<bool>(),
        )),
    ) {
        let cause = cause.as_deref();
        let on_hub = runner(&outcome, cause).result();
        prop_assert_eq!(on_hub == RunResult::Succeeded, outcome == "succeeded");
        prop_assert_eq!(on_hub == RunResult::Refused, outcome == "refused");
        if on_hub == RunResult::Stopped {
            prop_assert!(outcome == "stopped" && matches!(cause, Some("bot_stopped" | "operator")));
        }
        prop_assert_eq!(reason(Facts::RunnerRefused(cause)).result(), RunResult::Refused);

        let turn = turn.map(|((state, outcome), end, work_after, child_works)| LastTurn {
            state, outcome, end, work_after, child_works,
        });
        let completed = turn.as_ref()
            .is_some_and(|turn| turn.outcome.as_deref() == Some("completed") && !turn.work_after);
        let on_node = node(&state, cause, turn.as_ref()).result();
        prop_assert_eq!(on_node == RunResult::Succeeded, completed);
        if on_node == RunResult::Stopped {
            let asked = turn.as_ref().is_some_and(|turn| turn.end.as_deref() == Some("asked"));
            prop_assert!(asked || cause == Some("thread_ended"));
        }
    }
}

#[test]
fn thr_296_each_stored_reason_is_read_back() {
    for reason in RunReason::ALL {
        assert_eq!(RunReason::parse(reason.as_str()), Some(*reason));
    }
    assert_eq!(RunReason::parse("ended"), None);
}
