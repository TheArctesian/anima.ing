use super::*;
use anima_os_jobs::{AfterRestart, Progress, Record, Unit};
use serde_json::json;
use uuid::Uuid;

/// The time of the samples of the backup program.
const NOW: u64 = 1_798_514_100;
const DAY: u64 = 24 * 60 * 60;

fn job(number: u8, kind: &str, state: State, updated_at: u64) -> Job {
    let name = |text: &str| Name::try_from(text).expect("name");
    let record = Record {
        schema: 1,
        id: Uuid::parse_str(&format!("0199b1c2-9f40-7d11-a2b3-0000000000{number:02}")).expect("id"),
        owner: name(OWNER),
        kind: name(kind),
        subject: "Family photos".try_into().expect("subject"),
        state,
        step: Some(name(if kind == RESTORE {
            "restoring"
        } else {
            "copying"
        })),
        error: (state == State::Failed).then(|| name("no-space")),
        after_restart: AfterRestart::Check,
        can_cancel: state == State::Running,
        cancel_requested: false,
        created_at: updated_at - 60,
        updated_at,
        cleared_at: None,
        revision: 3,
    };
    Job {
        active: record.active(),
        record,
        progress: None,
    }
}

fn running(number: u8, kind: &str, (done, total, unit): (u64, u64, Unit)) -> Job {
    let total = Some(total);
    Job {
        progress: Some(Progress { done, total, unit }),
        ..job(number, kind, State::Running, NOW)
    }
}

fn answer(jobs: Vec<Job>) -> Value {
    let rows = jobs.into_iter().map(|job| Row::Job(Box::new(job)));
    serde_json::to_value(work(rows.collect(), NOW)).expect("answer")
}

/// The checks of the page in a browser answer with this file, so it must be what is sent.
#[test]
fn the_sample_of_the_page_is_the_answer() {
    let mut cleared = job(9, "backup-restore", State::Succeeded, NOW);
    cleared.record.cleared_at = Some(NOW);
    cleared.active = cleared.record.active();
    let sent = answer(vec![
        job(8, "backup-restore", State::Succeeded, NOW - 8 * DAY),
        cleared,
        job(7, "backup", State::Succeeded, NOW),
        job(6, "backup-restore", State::Cancelled, NOW),
        job(5, "backup-restore", State::Succeeded, NOW - 6 * DAY),
        job(4, "backup-restore", State::Interrupted, NOW - 3 * DAY),
        job(3, "backup-test", State::Failed, NOW - 2 * DAY),
        running(2, "backup-restore", (620, 1_000, Unit::Bytes)),
        running(1, "backup", (1, 3, Unit::Things)),
    ]);
    let sample: Value =
        serde_json::from_str(include_str!("../../../../../samples/backup-jobs.json"))
            .expect("sample");
    assert_eq!(sent, sample, "the answer is {sent:#}");
}

#[test]
fn the_list_is_bounded_and_running_work_is_never_cut() {
    let ended = (10..70).map(|number| job(number, "backup", State::Failed, NOW));
    let sent = answer(
        ended
            .chain([running(1, "backup", (1, 3, Unit::Things))])
            .collect(),
    );
    assert_eq!(sent["jobs"].as_array().map(Vec::len), Some(MOST));
    assert_eq!(sent["jobs"][0]["state"], "running");
    assert_eq!(sent["complete"], false);
    assert!(sent.to_string().len() < 32 * 1024);
}

#[test]
fn a_record_that_cannot_be_read_leaves_the_list_incomplete() {
    let owner = Name::try_from(OWNER).expect("name");
    let damaged = Row::Unreadable(anima_os_jobs::Unreadable { owner, id: None });
    assert!(!work(vec![damaged], NOW).complete);
    assert!(work(Vec::new(), NOW).complete);
}

#[test]
fn only_the_folder_of_the_backup_program_is_read() {
    let sources = owner(Path::new("/nonexistent")).expect("source");
    let owners: Vec<_> = sources.iter().map(|source| source.owner.as_str()).collect();
    assert_eq!((owners, sources[0].uid), (vec!["backup"], 0));
}

#[tokio::test]
async fn the_read_takes_no_arguments() {
    assert!(read(&json!({"kind":"backup"})).await.is_err());
}
