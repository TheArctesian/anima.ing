//! A port or an admission that changed after the machine check never reaches the engine (H177).
//!
//! The admission and apply code is the production module; the engine is the synthetic provider
//! of `fixture.rs`. No daemon calls this module yet, and the K10 item carries no port list, so
//! each test gives the program one of the two possible sources of the approved ports: the proof
//! (the file must then match it) or the released Compose file (the proof must then match it).

use super::super::*;
use super::fixture::{ADMISSION, ATTEMPT, Engine, approved, compose, target};

const ENVIRONMENT: &[u8] = b"CARD_DEBUG=true\n";

fn substituted() -> String {
    compose().replace("published: 41001", "published: 41002")
}

fn checked() -> (Admission, Engine) {
    let mut admission = Admission::default();
    let mut engine = Engine::default();
    admission
        .check(&mut engine, target(), (ADMISSION, Instant::now()))
        .unwrap();
    (admission, engine)
}

fn apply(
    admission: &mut Admission,
    engine: &mut Engine,
    (approval, file): (&Approved, &str),
) -> Result<(), Refusal> {
    let files = Files {
        compose: file.as_bytes(),
        environment: Some(ENVIRONMENT),
    };
    let lease = Instant::now() + Duration::from_secs(90);
    admission.apply(engine, (approval, files), (ATTEMPT, lease))
}

#[test]
fn h177_a_released_file_with_another_port_than_the_admitted_target_is_refused() {
    let (mut admission, mut engine) = checked();
    let file = substituted();
    let approval = approved(&file, ENVIRONMENT);

    let result = apply(&mut admission, &mut engine, (&approval, &file));

    assert_eq!(result, Err(Refusal::FileMismatch));
    assert_eq!(engine.trace, ["observe"]);
    assert_eq!(engine.started_ids, [] as [String; 0]);
}

#[test]
fn h177_an_approved_target_with_another_port_than_the_check_is_refused() {
    let (mut admission, mut engine) = checked();
    let file = substituted();
    let mut approval = approved(&file, ENVIRONMENT);
    approval.target.ports[0].published = 41002;

    let result = apply(&mut admission, &mut engine, (&approval, &file));

    assert_eq!(result, Err(Refusal::CheckExpired));
    assert_eq!(engine.trace, ["observe"]);
    assert_eq!(engine.started_ids, [] as [String; 0]);
}

#[test]
fn h177_an_apply_that_names_another_admission_is_refused() {
    let (mut admission, mut engine) = checked();
    let file = compose();
    let mut approval = approved(&file, ENVIRONMENT);
    approval.admission_id = [9; 16];

    let result = apply(&mut admission, &mut engine, (&approval, &file));

    assert_eq!(result, Err(Refusal::CheckExpired));
    assert_eq!(engine.trace, ["observe"]);
    assert_eq!(engine.started_ids, [] as [String; 0]);
}
