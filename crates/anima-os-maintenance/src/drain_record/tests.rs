use super::{DrainRecord, Phase};
use crate::Operation;
use uuid::Uuid;

fn record() -> DrainRecord {
    DrainRecord::begin(Uuid::now_v7(), Operation::Activate, Uuid::from_u128(1), 100)
}

#[test]
fn a_deferred_drain_names_the_work_that_holds_it() {
    let mut record = record();
    record.waiting(&["container db".into()], 110);
    record.step(Phase::Reopened, 111);
    assert_eq!(record.waiting_on, ["container db"]);
    let phases: Vec<_> = record.phases.iter().map(|step| step.phase).collect();
    assert_eq!(phases, [Phase::Preparing, Phase::Waiting, Phase::Reopened]);
}

#[test]
fn the_first_start_after_a_sent_restart_ends_the_drain_once() {
    let mut record = record();
    record.drained(&["batch".into()], &["web".into()], 120);
    record.step(Phase::Dispatching, 121);
    assert!(!record.started(Uuid::from_u128(1), 130), "same boot");
    assert!(record.started(Uuid::from_u128(2), 200));
    assert!(!record.started(Uuid::from_u128(3), 300), "already ended");
    assert_eq!(record.last(), Some(Phase::Restarted));
    assert_eq!(
        (record.stopped.as_slice(), record.restart_after.as_slice()),
        (&["batch".to_owned()][..], &["web".to_owned()][..])
    );
}

#[test]
fn a_restart_that_was_not_sent_has_no_end_after_a_boot() {
    let mut record = record();
    record.step(Phase::Reopened, 101);
    assert!(!record.started(Uuid::from_u128(2), 200));
}

#[test]
fn the_record_keeps_its_last_phases_and_bounded_names() {
    let mut record = record();
    for at in 0..40 {
        record.step(Phase::Waiting, at);
    }
    let names: Vec<String> = (0..100).map(|index| format!("job {index}")).collect();
    record.waiting(&names, 50);
    assert_eq!(record.phases.len(), 16);
    assert_eq!(record.last(), Some(Phase::Waiting));
    assert_eq!(record.waiting_on.len(), 32);
}

#[test]
fn the_record_reads_back_from_its_json() {
    let mut record = record();
    record.waiting(&["build 0192f6b0".into()], 105);
    let bytes = serde_json::to_vec(&record).expect("encode");
    let text = String::from_utf8(bytes.clone()).expect("text");
    assert!(
        text.contains("\"waitingOn\":[\"build 0192f6b0\"]"),
        "{text}"
    );
    assert_eq!(
        serde_json::from_slice::<DrainRecord>(&bytes).expect("decode"),
        record
    );
}
