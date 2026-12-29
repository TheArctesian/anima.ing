//! New tries of work that failed before.
use crate::{Machine, NOW, draft, name};
use anima_os_jobs::{AfterRestart, Error, Record, Result, StartedBy};
use uuid::Uuid;

/// A try of work on `subject` that fails.
fn failed_try(machine: &Machine, subject: &str, by: StartedBy) -> Result<Uuid> {
    let mut wanted = draft(Uuid::now_v7(), "copy", AfterRestart::None);
    wanted.subject = subject.try_into().expect("subject");
    let id = machine.journal.retry(wanted, by, NOW)?.id;
    let worker = machine.start(id);
    worker.fail(name("no-space"), NOW).expect("fail");
    Ok(id)
}

fn open_jobs(machine: &Machine) -> Vec<Uuid> {
    let all = machine.journal.list().expect("list").into_iter();
    all.filter(Record::active).map(|record| record.id).collect()
}

#[test]
fn a_new_try_takes_the_place_of_earlier_failures_of_the_same_work() {
    let machine = Machine::new();
    let other = machine.failed(NOW);
    let killed = machine.queued(AfterRestart::None);
    drop(machine.start(killed));
    machine.recover(NOW);
    let mut last = Uuid::nil();
    for _ in 0..200 {
        last = failed_try(&machine, "Photos", StartedBy::Schedule).expect("room");
    }
    let films = failed_try(&machine, "Films", StartedBy::Schedule).expect("room");
    let mut left = open_jobs(&machine);
    left.sort_unstable();
    let mut expected = vec![other, killed, last, films];
    expected.sort_unstable();
    assert_eq!(left, expected);
}

#[test]
fn failures_never_refuse_new_work_and_a_schedule_leaves_room_for_a_person() {
    let machine = Machine::new();
    for number in 0..300 {
        let subject = format!("Folder {number}");
        failed_try(&machine, &subject, StartedBy::Schedule).expect("the oldest leave");
        assert!(open_jobs(&machine).len() <= 112);
    }
    let newest = failed_try(&machine, "Photos", StartedBy::Person).expect("person");
    let left = open_jobs(&machine);
    assert_eq!((left.len(), left.contains(&newest)), (113, true));
}

#[test]
fn a_schedule_cannot_use_the_room_of_a_person() {
    let machine = Machine::new();
    for _ in 0..112 {
        machine.queued(AfterRestart::None);
    }
    let refused = failed_try(&machine, "Photos", StartedBy::Schedule);
    assert!(matches!(refused, Err(Error::Full)));
    failed_try(&machine, "Photos", StartedBy::Person).expect("person");
}
