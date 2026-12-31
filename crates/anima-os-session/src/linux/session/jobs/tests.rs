use super::*;
use anima_os_jobs::{AfterRestart, Draft, Journal, Record};
use serde_json::json;

const NOW: u64 = 1_800_000_000;

fn name(text: &str) -> Name {
    text.try_into().expect("name")
}

fn row(at: u64, state: State) -> Row {
    row_of("drives", at, state)
}

pub fn row_of(owner: &str, at: u64, state: State) -> Row {
    let draft = Draft {
        id: uuid::Uuid::now_v7(),
        kind: name("replace"),
        subject: "Drive in bay 2".try_into().expect("subject"),
        after_restart: AfterRestart::None,
    };
    let folder = tempfile::tempdir().expect("folder");
    let folders = Folders {
        records: folder.path().join("persist"),
        volatile: folder.path().join("run"),
    };
    fs::create_dir(&folders.records).expect("records");
    fs::create_dir(&folders.volatile).expect("volatile");
    let journal = Journal::open(&folders, name(owner)).expect("journal");
    let record = Record {
        state,
        ..journal.create(draft, at).expect("record")
    };
    Row::Job(Box::new(anima_os_jobs::Job {
        record,
        active: true,
        progress: None,
    }))
}

#[test]
fn work_that_needs_a_person_is_never_hidden_by_running_work() {
    let mut rows: Vec<_> = (0..40).map(|at| row(NOW + at, State::Running)).collect();
    rows.push(row(NOW + 50, State::Failed));
    let (jobs, unreadable) = list(rows, Some(&json!({})), &BroughtOver::Absent);
    assert_eq!((jobs.active.len(), jobs.attention.len()), (31, 1));
    assert_eq!(jobs.more, 9);
    assert!(jobs.complete && unreadable.is_empty());
    assert_eq!(jobs.active[0].since, Some(NOW));
}

#[test]
fn a_damaged_record_or_an_unread_updater_leaves_the_list_incomplete() {
    let damaged = Row::Unreadable(Unreadable {
        owner: name("drives"),
        id: None,
    });
    let (jobs, unreadable) = list(
        vec![damaged, row(NOW, State::Running)],
        Some(&json!({})),
        &BroughtOver::Absent,
    );
    assert_eq!((jobs.active.len(), unreadable.len()), (1, 1));
    assert!(!jobs.complete);
    assert!(!list(Vec::new(), None, &BroughtOver::Absent).0.complete);
}

#[test]
fn every_folder_is_an_owner_and_none_is_not_an_error() {
    let folder = tempfile::tempdir().expect("folder");
    let records = folder.path().join("anima-jobs");
    assert!(sources(&records).expect("no owner yet").is_empty());
    fs::create_dir_all(records.join("drives")).expect("owner");
    let owners = sources(&records).expect("owners");
    assert_eq!(owners[0].owner, name("drives"));
    assert_eq!(owners[0].uid, 0);
    fs::create_dir(records.join("Not a name")).expect("folder");
    assert!(sources(&records).is_err());
}
