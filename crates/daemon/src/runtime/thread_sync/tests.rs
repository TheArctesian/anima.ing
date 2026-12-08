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
