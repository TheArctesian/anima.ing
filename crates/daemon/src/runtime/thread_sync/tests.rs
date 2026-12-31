use agent_threads::control::Listing;

use super::*;

#[test]
fn a_new_publication_request_reissues_a_summary_sent_before_the_request_was_seen() {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().to_owned());
    let row = ThreadSummary {
        runner_id: Uuid::from_u128(1),
        program: "claude_code".to_owned(),
        state: "idle".to_owned(),
        title: "Fixture".to_owned(),
        started_at: Utc::now(),
        activity_at: Utc::now(),
        revision: 0,
        repository: Some("fixture".to_owned()),
        prompted_at: None,
        marks: None,
    };
    let first = revised(&home, vec![row.clone()], None, &BTreeMap::new()).expect("first summary");
    let old_revision = first.summaries[0].revision;
    let last = Offered {
        rows: first.summaries,
        requests: BTreeMap::new(),
    };
    let requests = BTreeMap::from([(row.runner_id, old_revision - 1)]);

    let batch = revised(&home, vec![row.clone()], Some(&last), &requests)
        .expect("the new request needs a summary marked for publication");

    assert!(batch.summaries[0].revision > old_revision);
    let offered = Offered {
        rows: batch.summaries,
        requests: requests.clone(),
    };
    assert!(revised(&home, vec![row], Some(&offered), &requests).is_none());
}

/// A thread as a runner of before the times of the prompt recorded it.
fn recorded(started: DateTime<Utc>) -> ThreadRow {
    serde_json::from_value(serde_json::json!({
        "id": Uuid::from_u128(1), "program": "codex", "state": "idle", "mode": "ask",
        "folder": "/w/anima", "started": started, "session": Uuid::from_u128(7), "title": "Fixture",
        "open": [],
    }))
    .unwrap()
}

#[test]
fn th61_a_prompt_that_the_runner_does_not_know_is_not_said() {
    let started = Utc::now() - chrono::TimeDelta::days(9);
    let settings = UsageSettings::default();
    let row = recorded(started);
    let said = summary(&row, Path::new("/w"), &settings).unwrap();
    assert_eq!((said.prompted_at, said.activity_at), (None, started));

    let prompted = Some(started + chrono::TimeDelta::days(1));
    let row = ThreadRow { prompted, ..row };
    let said = summary(&row, Path::new("/w"), &settings).unwrap();
    assert_eq!(
        (said.prompted_at, Some(said.activity_at)),
        (prompted, prompted)
    );
}

#[test]
fn th61_only_a_mark_that_the_runner_does_not_hold_is_taken() {
    let row = recorded(Utc::now());
    let asked = |runner: Uuid, at: DateTime<Utc>| daemon_core::wire::AskedMarks {
        runner_id: runner,
        marks: daemon_core::wire::ThreadMarks {
            settled_at: Some(at),
            ..Default::default()
        },
    };
    let (session, at) = (Uuid::from_u128(7), Utc::now());
    let threads = [row];
    let taken = marks::newer(vec![asked(threads[0].id, at)], &threads, &[]);
    let named: Vec<Uuid> = taken.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        named,
        [threads[0].id, session],
        "the desktop lists a driven thread by its own ID and a session file by its session"
    );

    let held = |name: Uuid| Listing {
        thread: name,
        marks: taken[0].1,
        ..Listing::default()
    };
    let again = || vec![asked(threads[0].id, at), asked(Uuid::from_u128(3), at)];
    let both = [held(threads[0].id), held(session)];
    assert_eq!(marks::newer(again(), &threads, &both), []);
    let left = marks::newer(again(), &threads, &both[..1]);
    assert_eq!(left, [(session, taken[0].1)]);
}

#[test]
fn th61_the_newest_mark_under_either_name_of_a_thread_is_published() {
    let row = recorded(Utc::now());
    let settled = |minutes| agent_threads::control::Marks {
        settled_at: Some(Utc::now() - chrono::TimeDelta::minutes(minutes)),
        ..Default::default()
    };
    let (own, session) = (settled(1), settled(2));
    let both = [(row.id, own), (Uuid::from_u128(7), session)];
    assert_eq!(marks::newest(&row, &both.into()), own);
    assert_eq!(
        marks::newest(&row, &both[1..].iter().copied().collect()),
        session
    );
    assert_eq!(marks::newest(&row, &[].into()).changed_at(), None);
}

#[test]
fn th61_a_mark_or_a_restart_is_no_work_and_a_new_state_is() {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().to_owned());
    let worked = Utc::now() - chrono::TimeDelta::days(9);
    let row = ThreadSummary {
        runner_id: Uuid::from_u128(1),
        program: GROK.to_owned(),
        state: "idle".to_owned(),
        title: "Fixture".to_owned(),
        started_at: worked,
        activity_at: worked,
        revision: 0,
        repository: None,
        prompted_at: Some(worked),
        marks: Some(daemon_core::wire::ThreadMarks::default()),
    };
    let none = BTreeMap::new();
    let next = |row: &ThreadSummary, last: Option<Vec<ThreadSummary>>| {
        let last = last.map(|rows| Offered {
            rows,
            requests: BTreeMap::new(),
        });
        revised(&home, vec![row.clone()], last.as_ref(), &none)
            .expect("a change")
            .summaries
    };

    let started = next(&row, None);
    assert_eq!(started[0].activity_at, worked);

    let mut settled = row.clone();
    settled.marks.as_mut().unwrap().settled_at = Some(Utc::now());
    let marked = next(&settled, Some(started));
    assert_eq!(marked[0].activity_at, worked);
    assert_eq!(marked[0].marks, settled.marks);

    settled.state = "working".to_owned();
    assert!(next(&settled, Some(marked))[0].activity_at > worked);
}
