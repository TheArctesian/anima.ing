//! What the owner of a journal can do, and what survives when its program ends.
use crate::{Machine, NOW, draft, name, progress};
use anima_os_jobs::{AfterRestart, Error, Journal, State};
use std::time::{Duration, Instant};
use uuid::Uuid;

#[test]
fn a_repeated_request_gives_the_same_job() {
    let machine = Machine::new();
    let id = machine.succeeded(NOW);
    let again = machine
        .journal
        .create(draft(id, "replace", AfterRestart::None), NOW + 5)
        .expect("again");
    assert_eq!(again.state, State::Succeeded);
    let other = machine
        .journal
        .create(draft(id, "check", AfterRestart::None), NOW);
    assert!(matches!(other, Err(Error::Conflict)));
}

#[test]
fn requests_at_the_same_time_make_one_job() {
    let machine = Machine::new();
    let id = Uuid::now_v7();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let journal = Journal::open(&machine.folders, name("drives")).expect("open");
                let job = journal.create(draft(id, "replace", AfterRestart::None), NOW);
                assert_eq!(job.expect("create").revision, 1);
            });
        }
    });
    assert_eq!(machine.journal.list().expect("list").len(), 1);
}

#[test]
fn a_damaged_record_does_not_let_the_request_run_twice() {
    let machine = Machine::new();
    let id = machine.succeeded(NOW);
    std::fs::write(machine.record(id), "{").expect("damage");
    let again = machine
        .journal
        .create(draft(id, "replace", AfterRestart::None), NOW);
    assert!(matches!(again, Err(Error::Damaged)));
}

#[test]
fn only_one_worker_has_a_job_and_a_finished_job_never_starts_again() {
    let machine = Machine::new();
    let (id, worker) = machine.running(AfterRestart::Resume);
    assert!(matches!(machine.journal.start(id, NOW), Err(Error::Busy)));
    worker.succeed(NOW).expect("succeed");
    assert_eq!(
        machine.refusal(id),
        "The job cannot do this while it is succeeded."
    );
}

#[test]
fn a_waiting_job_goes_on_after_a_person_acts() {
    let machine = Machine::new();
    let (id, worker) = machine.running(AfterRestart::None);
    let record = worker.wait(name("choose-drive"), NOW).expect("wait");
    assert_eq!(record.state, State::Waiting);
    assert!(record.active());
    let worker = machine.start(id);
    assert_eq!(worker.record().state, State::Running);
}

#[test]
fn cancel_stops_queued_work_at_once_and_running_work_at_a_safe_place() {
    let machine = Machine::new();
    let queued = machine.queued(AfterRestart::None);
    let record = machine.journal.request_cancel(queued, NOW).expect("cancel");
    assert_eq!(record.state, State::Cancelled);
    assert!(!record.active());
    assert!(machine.journal.start(queued, NOW).is_err());

    let (running, mut worker) = machine.running(AfterRestart::None);
    worker.step(name("erasing"), false, NOW).expect("step");
    let refused = machine.journal.request_cancel(running, NOW);
    assert!(matches!(refused, Err(Error::NotAllowed(State::Running))));
    worker.step(name("copying"), true, NOW).expect("step");
    assert!(!worker.cancel_requested().expect("read"));
    machine.journal.request_cancel(running, NOW).expect("ask");
    assert!(worker.cancel_requested().expect("read"));
    let record = worker.cancelled(NOW).expect("cancelled");
    assert_eq!(record.state, State::Cancelled);
}

#[test]
fn a_worker_cannot_say_cancelled_when_nobody_asked() {
    let machine = Machine::new();
    let (_, worker) = machine.running(AfterRestart::None);
    assert!(worker.cancelled(NOW).is_err());
}

#[test]
fn progress_is_written_at_most_once_a_second() {
    let machine = Machine::new();
    let (_, mut worker) = machine.running(AfterRestart::None);
    let revision = worker.record().revision;
    let start = Instant::now();
    assert!(worker.progress(progress(1, None), start).expect("first"));
    let early = start + Duration::from_millis(999);
    assert!(!worker.progress(progress(2, None), early).expect("early"));
    let later = start + Duration::from_secs(1);
    assert!(worker.progress(progress(3, None), later).expect("later"));
    let record = machine.journal.get(worker.record().id).expect("get");
    assert_eq!(
        record.revision, revision,
        "progress leaves the record alone"
    );
}

#[test]
fn a_failed_write_leaves_the_record_as_it_was() {
    let machine = Machine::new();
    let (id, mut worker) = machine.running(AfterRestart::None);
    let before = std::fs::read(machine.record(id)).expect("before");
    // A folder in the place of the temporary file makes the write fail, for root too.
    let blocked = machine.record(id).with_extension("pending");
    std::fs::create_dir(&blocked).expect("block");
    assert!(worker.step(name("copying"), true, NOW).is_err());
    assert_eq!(std::fs::read(machine.record(id)).expect("after"), before);
    std::fs::remove_dir(blocked).expect("unblock");
    worker.step(name("copying"), true, NOW).expect("step");
}

#[test]
fn a_folder_that_others_can_write_to_is_refused() {
    use std::os::unix::fs::PermissionsExt as _;
    let machine = Machine::new();
    let folder = machine.folders.records.join("drives");
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o777)).expect("mode");
    assert!(Journal::open(&machine.folders, name("drives")).is_err());
}

#[test]
fn an_end_that_cannot_be_saved_gives_the_worker_back() {
    let machine = Machine::new();
    let (id, worker) = machine.running(AfterRestart::Resume);
    let blocked = machine.record(id).with_extension("pending");
    std::fs::create_dir(&blocked).expect("block");
    let unfinished = worker.succeed(NOW).expect_err("no room");
    let found = machine.recover(NOW);
    assert!(found.is_empty(), "the worker still has the job");
    std::fs::remove_dir(blocked).expect("unblock");
    unfinished.worker.fail(name("no-space"), NOW).expect("end");
    assert_eq!(machine.state(id), State::Failed);
}

/// A worker that goes away without a result, as in a power loss.
fn interrupted(machine: &Machine, after_restart: AfterRestart) -> Uuid {
    let id = machine.queued(after_restart);
    drop(machine.start(id));
    id
}

#[test]
fn recovery_marks_lost_work_and_leaves_running_work() {
    let machine = Machine::new();
    let lost = interrupted(&machine, AfterRestart::Check);
    let (_, worker) = machine.running(AfterRestart::Resume);
    let found = machine.recover(NOW);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].record.id, lost);
    assert_eq!(found[0].record.state, State::Interrupted);
    assert_eq!(found[0].action, AfterRestart::Check);
    worker.succeed(NOW).expect("still running");
}

#[test]
fn lost_work_never_starts_before_recovery() {
    let machine = Machine::new();
    let id = interrupted(&machine, AfterRestart::Resume);
    assert_eq!(
        machine.refusal(id),
        "The job cannot do this while it is running."
    );
    machine.recover(NOW);
    let again = machine.recover(NOW);
    assert_eq!(again.len(), 1, "a crash after recovery loses nothing");
    machine.start(id);
}

#[test]
fn work_that_must_ask_a_person_does_not_start_again() {
    let machine = Machine::new();
    let id = interrupted(&machine, AfterRestart::None);
    machine.recover(NOW);
    assert_eq!(
        machine.refusal(id),
        "The job cannot do this while it is interrupted."
    );
}

#[test]
fn dismissed_work_does_not_come_back() {
    let machine = Machine::new();
    let id = interrupted(&machine, AfterRestart::Resume);
    machine.journal.dismiss(id, NOW).expect("dismiss");
    assert!(machine.recover(NOW).is_empty());
    assert!(machine.journal.start(id, NOW).is_err());
}

#[test]
fn the_leftover_of_a_killed_create_is_removed() {
    let machine = Machine::new();
    let id = Uuid::now_v7();
    let leftover = machine.record(id).with_extension("pending");
    std::fs::write(&leftover, "{\"schema\":1").expect("leftover");
    machine.recover(NOW);
    assert!(!leftover.exists());
    let record = machine
        .journal
        .create(draft(id, "replace", AfterRestart::None), NOW);
    assert_eq!(record.expect("create").state, State::Queued);
}

#[test]
fn a_success_saved_just_before_a_crash_still_clears_the_failure() {
    let machine = Machine::new();
    let failure = machine.failed(NOW);
    let before = std::fs::read(machine.record(failure)).expect("read");
    machine.succeeded(NOW + 1);
    // As if the program was killed between the two writes.
    std::fs::write(machine.record(failure), before).expect("undo the second write");
    machine.recover(NOW + 2);
    let record = machine.journal.get(failure).expect("get");
    assert!(!record.active());
}

const DAY: u64 = 24 * 3600;

#[test]
fn success_leaves_the_list_and_stays_seven_days() {
    let machine = Machine::new();
    let id = machine.succeeded(NOW);
    assert!(!machine.active(id));
    machine.recover(NOW + 7 * DAY);
    assert!(machine.record(id).exists());
    machine.recover(NOW + 7 * DAY + 1);
    assert!(!machine.record(id).exists());
    assert!(!machine.volatile(&format!("{id}.lock")).exists());
}

#[test]
fn age_never_removes_a_failure_until_a_person_dismisses_it() {
    let machine = Machine::new();
    let id = machine.failed(NOW);
    let later = NOW + 400 * DAY;
    machine.recover(later);
    assert!(machine.active(id));
    machine.journal.dismiss(id, later).expect("dismiss");
    assert!(!machine.active(id));
    machine.recover(later + 8 * DAY);
    assert!(!machine.record(id).exists());
}

#[test]
fn only_a_success_of_the_same_work_clears_a_failure() {
    let machine = Machine::new();
    let failure = machine.failed(NOW);
    let other = Uuid::now_v7();
    let check = draft(other, "check", AfterRestart::None);
    machine.journal.create(check, NOW).expect("create");
    let worker = machine.start(other);
    worker.succeed(NOW).expect("succeed");
    assert!(machine.active(failure));
    // The same second as the failure: the order of the two is still known here.
    machine.succeeded(NOW);
    assert!(!machine.active(failure));
}

#[test]
fn a_failure_after_a_success_stays() {
    let machine = Machine::new();
    machine.succeeded(NOW);
    let failure = machine.failed(NOW);
    let later = machine.failed(NOW + 1);
    machine.recover(NOW + 2);
    assert!(machine.active(failure) && machine.active(later));
}

#[test]
fn open_jobs_have_a_limit_and_damaged_records_count() {
    let machine = Machine::new();
    for _ in 0..127 {
        machine.queued(AfterRestart::None);
    }
    std::fs::write(machine.record(Uuid::now_v7()), "{").expect("damaged");
    let refused = machine
        .journal
        .create(draft(Uuid::now_v7(), "replace", AfterRestart::None), NOW);
    assert!(matches!(refused, Err(Error::Full)));
}

#[test]
fn only_the_newest_finished_jobs_stay() {
    let machine = Machine::new();
    let oldest = machine.succeeded(NOW);
    let text = std::fs::read_to_string(machine.record(oldest)).expect("read");
    for second in 1..=256 {
        let id = Uuid::now_v7();
        let later = format!("\"updatedAt\":{}", NOW + second);
        let record = text
            .replace(&oldest.to_string(), &id.to_string())
            .replace(&format!("\"updatedAt\":{NOW}"), &later);
        std::fs::write(machine.record(id), record).expect("plant");
    }
    machine.recover(NOW + 300);
    assert!(!machine.record(oldest).exists());
    assert_eq!(machine.journal.list().expect("list").len(), 256);
}

#[test]
fn dismiss_removes_a_record_that_cannot_be_read_and_refuses_live_work() {
    let machine = Machine::new();
    let damaged = Uuid::now_v7();
    std::fs::write(machine.record(damaged), "{").expect("damaged");
    machine.journal.dismiss(damaged, NOW).expect("dismiss");
    assert!(!machine.record(damaged).exists());

    let id = machine.queued(AfterRestart::None);
    assert!(machine.journal.dismiss(id, NOW).is_err(), "queued");
    let _worker = machine.start(id);
    assert!(matches!(machine.journal.dismiss(id, NOW), Err(Error::Busy)));
}
