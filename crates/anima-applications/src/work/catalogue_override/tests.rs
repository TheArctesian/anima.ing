mod fixture;
mod substitution;

use super::*;
use fixture::{ADMISSION, ATTEMPT, Change, Engine, approved, compose, created, target};

fn files<'a>(compose: &'a str, environment: &'a [u8]) -> Files<'a> {
    Files {
        compose: compose.as_bytes(),
        environment: Some(environment),
    }
}

#[test]
fn h75_disposable_launch_checks_the_final_file_and_starts_exactly_once() {
    let mut proof = Admission::default();
    let mut engine = Engine::default();
    let compose = compose();
    let env = b"CARD_DEBUG=true\n";
    let approval = approved(&compose, env);
    let started = Instant::now();
    proof
        .check(&mut engine, target(), (ADMISSION, started))
        .unwrap();
    let lease = started + Duration::from_secs(90);
    proof
        .apply(
            &mut engine,
            (&approval, files(&compose, env)),
            (ATTEMPT, lease),
        )
        .unwrap();
    assert_eq!(
        engine.trace,
        [
            "observe",
            "observe",
            "record",
            "observe",
            "create-only",
            "inspect-all",
            "start-by-id"
        ]
    );
    assert_eq!(engine.started_ids, created().containers);
    let retry = proof.apply(
        &mut engine,
        (&approval, files(&compose, env)),
        (ATTEMPT, lease),
    );
    assert_eq!(retry, Err(Refusal::CheckExpired));
    assert_eq!(engine.trace.len(), 7);
}

#[test]
fn h75_disposable_launch_does_not_start_on_unconfirmed_identity_or_retry_ambiguous_effects() {
    for (change, refusal, last) in [
        (Change::ProjectCreated, Refusal::ProjectExists, "observe"),
        (Change::Collision, Refusal::HostPortInUse, "observe"),
        (Change::LateCollision, Refusal::HostPortInUse, "observe"),
        (
            Change::ConflictingStart,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (Change::Generation, Refusal::PolicyChanged, "observe"),
        (Change::Mount, Refusal::OutcomeUnconfirmed, "inspect-all"),
        (
            Change::WrongPort,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (
            Change::WrongAddress,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (
            Change::AlreadyRunning,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (
            Change::UnknownCreate,
            Refusal::OutcomeUnconfirmed,
            "create-only",
        ),
        (
            Change::UnknownInspect,
            Refusal::OutcomeUnconfirmed,
            "inspect-all",
        ),
        (
            Change::UnknownStart,
            Refusal::OutcomeUnconfirmed,
            "start-by-id",
        ),
    ] {
        assert_launch_refusal(change, refusal, last);
    }
}

#[test]
fn h75_rejects_names_and_invalid_ids_before_inspection() {
    for change in [
        Change::ContainerName,
        Change::ShortContainer,
        Change::InvalidNetwork,
        Change::ShortNetwork,
    ] {
        assert_launch_refusal(change, Refusal::OutcomeUnconfirmed, "create-only");
    }
}

fn assert_launch_refusal(change: Change, refusal: Refusal, last: &str) {
    let compose = compose();
    let env = b"CARD_DEBUG=true\n";
    let approval = approved(&compose, env);
    let mut proof = Admission::default();
    let mut engine = Engine::with(change);
    let started = Instant::now();
    proof
        .check(&mut engine, target(), (ADMISSION, started))
        .unwrap();
    let lease = started + Duration::from_secs(90);
    let result = proof.apply(
        &mut engine,
        (&approval, files(&compose, env)),
        (ATTEMPT, lease),
    );
    assert_eq!(result, Err(refusal), "{change:?}");
    assert_eq!(engine.trace.last(), Some(&last), "{change:?}");
    assert_eq!(engine.started_ids, [] as [String; 0]);
    if engine.trace.contains(&"record") {
        let steps = engine.trace.len();
        let retry = proof.apply(
            &mut engine,
            (&approval, files(&compose, env)),
            (ATTEMPT, lease),
        );
        assert_eq!(retry, Err(Refusal::CheckExpired));
        assert_eq!(engine.trace.len(), steps);
    }
}

#[test]
fn h75_disposable_recheck_refuses_changed_files_and_stale_probe() {
    let mut proof = Admission::default();
    let mut engine = Engine::default();
    let start = Instant::now();
    let compose = compose();
    let env = b"CARD_DEBUG=true\n";
    let approval = approved(&compose, env);
    proof
        .check(&mut engine, target(), (ADMISSION, start))
        .unwrap();
    assert_eq!(
        proof.apply(
            &mut engine,
            (&approval, files(&compose, b"CARD_DEBUG=false\n")),
            (ATTEMPT, start + WINDOW)
        ),
        Err(Refusal::FileMismatch)
    );
    proof.proof.as_mut().unwrap().expires = start;
    assert_eq!(
        proof.apply(
            &mut engine,
            (&approval, files(&compose, env)),
            (ATTEMPT, start + WINDOW)
        ),
        Err(Refusal::CheckExpired)
    );
    assert_eq!(engine.trace, ["observe"]);
}
