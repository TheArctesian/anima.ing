use super::*;
use crate::linux::{
    Error,
    session::jobs::{list, tests::row_of},
};
use anima_os_jobs::State as Recorded;
use serde_json::json;

const AT: u64 = 1_800_000_000;

fn entry(number: u8, state: &str) -> Value {
    json!({"id":format!("0199b1c2-9f40-7d11-a2b3-0000000000{number:02}"),"state":state,
        "from":{"kind":"server","name":"private-nas"},"folder":"Private folder",
        "items":[{"path":"private/path","skip":[]}],"check":{"files":10,"bytes":200},
        "done":{"files":5,"bytes":50},"error":null,"createdAt":AT,"endedAt":null})
}

fn brought(entries: &[Value]) -> BroughtOver {
    BroughtOver::of(Ok(json!({ "jobs": entries })))
}

#[test]
fn running_work_is_in_progress_and_work_that_stopped_needs_a_person() {
    let states = [
        "checking",
        "copying",
        "paused",
        "ready",
        "failed",
        "interrupted",
        "done",
        "cancelled",
    ];
    let entries: Vec<_> = (0..)
        .zip(states)
        .map(|(at, state)| entry(at, state))
        .collect();
    let (jobs, unreadable) = list(Vec::new(), Some(&json!({})), &brought(&entries));
    let rows = |jobs: &[Job]| -> Vec<_> {
        let row = |job: &Job| (job.state, job.step.clone(), job.percent);
        jobs.iter().map(row).collect()
    };
    let step = |text: &str| Some(text.to_owned());
    assert_eq!(
        rows(&jobs.active),
        [
            (JobState::Running, step("checking"), None),
            (JobState::Running, step("copying"), Some(25.0)),
            (JobState::Queued, step("paused"), Some(25.0)),
        ]
    );
    assert_eq!(
        rows(&jobs.attention),
        [
            (JobState::Waiting, step("ready-to-copy"), None),
            (JobState::Failed, None, None),
            (JobState::Interrupted, None, None),
        ]
    );
    assert!(jobs.complete && unreadable.is_empty());
    let sent = serde_json::to_string(&jobs).expect("jobs");
    assert!(!sent.to_lowercase().contains("private"), "{sent}");
}

#[test]
fn a_status_that_cannot_be_read_leaves_the_list_incomplete() {
    let complete = |brought: &BroughtOver| list(Vec::new(), Some(&json!({})), brought).0.complete;
    let refused = BroughtOver::of(Err(Error::Refused("The operation timed out.")));
    assert!(!complete(&refused));
    assert!(!complete(&BroughtOver::of(Ok(json!({"jobs":null})))));
    let odd = brought(&[entry(1, "failed"), entry(2, "splendid")]);
    assert!(!complete(&odd));
    assert_eq!(odd.jobs().len(), 1);
    let counted = |count: Value| BroughtOver::of(Ok(json!({"jobs":[],"unreadable":count})));
    assert!(!complete(&counted(json!(1))));
    assert!(complete(&counted(json!(0))) && complete(&counted(Value::Null)));
    let absent = std::io::Error::from(std::io::ErrorKind::NotFound);
    assert!(complete(&BroughtOver::of(Err(Error::Io(absent)))));
}

#[test]
fn a_copy_that_goes_back_to_ready_needs_the_person_in_its_one_row() {
    for recorded in [Recorded::Running, Recorded::Waiting] {
        let row = row_of("bring-over", AT, recorded);
        let Row::Job(job) = &row else {
            panic!("not a job")
        };
        let mut again = entry(1, "ready");
        again["id"] = json!(job.record.id);
        again["changed"] = json!({"files":9,"bytes":180,"leftCount":0});
        let (jobs, _) = list(vec![row.clone()], Some(&json!({})), &brought(&[again]));
        assert_eq!((jobs.active.len(), jobs.attention.len()), (0, 1));
        assert_eq!(jobs.attention[0].id, job.record.id.to_string());
        assert_eq!(jobs.attention[0].state, JobState::Waiting);
        assert_eq!(jobs.attention[0].percent, None);
    }
}

#[test]
fn a_record_is_not_a_second_row_and_one_that_is_left_out_stays_without_its_name() {
    let row = row_of("bring-over", AT, Recorded::Failed);
    let Row::Job(job) = &row else {
        panic!("not a job")
    };
    let mut same = entry(1, "failed");
    same["id"] = json!(job.record.id);
    let rows = |brought: &BroughtOver| {
        let (jobs, _) = list(vec![row.clone()], Some(&json!({})), brought);
        assert!(jobs.attention.iter().all(|job| job.subject.is_none()));
        assert!(jobs.attention.iter().all(|job| job.kind == KIND));
        jobs.attention.len()
    };
    assert_eq!(rows(&brought(&[same])), 1);
    assert_eq!(rows(&brought(&[])), 1);
    assert_eq!(rows(&BroughtOver::Unread), 1);
}

#[test]
fn a_job_that_a_person_cancelled_is_in_progress_until_it_ends() {
    let cancelled = |state: &str, cancelling: Value| {
        let mut entry = entry(1, state);
        entry["cancelling"] = cancelling;
        list(Vec::new(), Some(&json!({})), &brought(&[entry])).0
    };
    for state in ["checking", "copying", "paused", "ready"] {
        let jobs = cancelled(state, json!(true));
        assert!(jobs.attention.is_empty() && jobs.complete, "{state}");
        let [job] = &jobs.active[..] else {
            panic!("{state}")
        };
        assert_eq!(job.state, JobState::Running, "{state}");
        assert_eq!(job.step.as_deref(), Some("cancelling"), "{state}");
        assert_eq!(job.percent, None, "{state}");
    }
    for state in ["failed", "interrupted"] {
        let jobs = cancelled(state, json!(true));
        assert!(
            jobs.active.is_empty() && jobs.attention.len() == 1,
            "{state}"
        );
    }
    for state in ["done", "cancelled"] {
        let jobs = cancelled(state, json!(true));
        assert!(jobs.active.is_empty() && jobs.attention.is_empty());
    }
    for not in [json!(false), Value::Null] {
        assert_eq!(cancelled("ready", not).attention.len(), 1);
    }
}

#[test]
fn a_check_that_found_nothing_is_not_ready_to_copy() {
    let row = |state: &str, error: Value| {
        let mut entry = entry(1, state);
        entry["error"] = error;
        let (jobs, _) = list(Vec::new(), Some(&json!({})), &brought(&[entry]));
        assert!(jobs.active.is_empty() && jobs.complete);
        let [job] = &jobs.attention[..] else {
            panic!("{state}")
        };
        (job.state, job.step.clone())
    };
    let step = |text: &str| Some(text.to_owned());
    let gone = || json!({"code":"not_found","message":"x"});
    assert_eq!(
        row("ready", gone()),
        (JobState::Waiting, step("nothing-left"))
    );
    assert_eq!(row("failed", gone()), (JobState::Failed, None));
    for other in [Value::Null, json!({"code":"no_space","message":"x"})] {
        let ready = (JobState::Waiting, step("ready-to-copy"));
        assert_eq!(row("ready", other), ready);
    }
}
