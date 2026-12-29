//! New tries of work that failed before.
use crate::{Machine, NOW, draft, name};
use anima_os_jobs::{AfterRestart, Begun, Error, Record, Result, StartedBy, State};
use uuid::Uuid;

/// A try of work on `subject` that fails.
fn failed_try(machine: &Machine, subject: &str, by: StartedBy) -> Result<Uuid> {
    let mut wanted = draft(Uuid::now_v7(), "copy", AfterRestart::None);
    wanted.subject = subject.try_into().expect("subject");
    let id = wanted.id;
    let Begun::New(worker) = machine.journal.begin(wanted, by, NOW)? else {
        panic!("a new job");
    };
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

#[test]
fn work_that_begins_is_never_only_queued() {
    let machine = Machine::new();
    let wanted = || draft(Uuid::from_u128(7), "copy", AfterRestart::None);
    let begin = || machine.journal.begin(wanted(), StartedBy::Person, NOW);
    // Another program keeps the list for longer than a request waits.
    machine.recover(NOW);
    let lock = std::fs::File::open(machine.folders.records.join("drives/lock")).expect("lock");
    lock.lock().expect("held");
    assert!(matches!(begin(), Err(Error::Busy)));
    drop(lock);
    assert_eq!(open_jobs(&machine), [] as [Uuid; 0], "nothing was started");
    let Begun::New(worker) = begin().expect("begin") else {
        panic!("a new job");
    };
    assert_eq!(worker.record().state, State::Running);
    worker.succeed(NOW).expect("succeed");
    assert!(matches!(begin(), Ok(Begun::Present(_))));
}

#[test]
fn queued_work_that_lost_its_program_can_go_on_or_leave() {
    let machine = Machine::new();
    let again = machine.queued(AfterRestart::None);
    let Begun::New(worker) = machine
        .journal
        .begin(
            draft(again, "replace", AfterRestart::None),
            StartedBy::Person,
            NOW,
        )
        .expect("the same request")
    else {
        panic!("it was never started");
    };
    worker.succeed(NOW).expect("succeed");

    let (lost, resumes) = (
        machine.queued(AfterRestart::None),
        machine.queued(AfterRestart::Resume),
    );
    machine.recover(NOW);
    let state = |id| machine.journal.get(id).expect("get").state;
    assert_eq!(state(lost), State::Interrupted);
    machine.journal.dismiss(lost, NOW).expect("dismiss");
    machine.start(resumes).succeed(NOW).expect("succeed");
    assert_eq!(open_jobs(&machine), [] as [Uuid; 0]);
}
