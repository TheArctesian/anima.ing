use chrono::Utc;

use super::*;

#[test]
fn a_thread_of_grok_waits_until_the_hub_names_the_program() {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path().to_owned());
    let row = |id, program: &str| ThreadSummary {
        runner_id: Uuid::from_u128(id),
        program: program.to_owned(),
        state: "idle".to_owned(),
        title: String::new(),
        started_at: Utc::now(),
        activity_at: Utc::now(),
        revision: 1,
        repository: None,
        prompted_at: None,
        marks: None,
    };
    let mut pending = Pending::default();
    let batch = ThreadSummaries {
        count: 2,
        count_revision: 1,
        summaries: vec![row(1, "codex"), row(2, GROK)],
    };
    let policy = UsageSettings::read(&home).unwrap();
    pending.replace(Some((batch, policy, BTreeSet::new())));

    let first = pending.outgoing(Some(&home), false).expect("codex");
    assert_eq!(first.summaries, [pending.rows[&Uuid::from_u128(1)].clone()]);
    let receipt = ThreadSummariesReceipt {
        count_revision: 1,
        summaries: vec![daemon_core::wire::ThreadSummaryReceipt {
            runner_id: Uuid::from_u128(1),
            id: Uuid::from_u128(9),
            revision: 1,
        }],
    };
    pending.acknowledge(&first, &receipt);
    assert_eq!(pending.outgoing(Some(&home), false), None);

    // The hub is updated while no thread changes: the count goes again, and its answer says so.
    let answered = Utc::now();
    pending.answered = Some(answered);
    pending.ask_again(false, answered + TimeDelta::minutes(9));
    assert_eq!(pending.outgoing(Some(&home), false), None);
    pending.ask_again(false, answered + ASKS_AGAIN);
    let asked = pending.outgoing(Some(&home), false).expect("the count");
    assert_eq!((asked.count, asked.summaries.len()), (2, 0));

    let second = pending.outgoing(Some(&home), true).expect("grok");
    assert_eq!(second.summaries[0].program, GROK);
}
