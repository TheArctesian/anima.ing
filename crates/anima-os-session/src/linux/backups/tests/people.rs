//! The people in a copy of the server.
use super::*;

const LATE: &str =
    "This takes longer than expected and may still finish. Look at the list before you try again.";

fn one() -> Value {
    json!({"copy":copy()})
}

#[tokio::test]
async fn people_come_back_in_one_call_with_a_job_of_its_own() {
    let reply = json!({"job":PLACE,"copy":copy(),"state":"no_network"});
    let machine = Machine::new(&done(&reply));
    let answer = machine.ask("backup-people-restore", one()).await;
    let answer = answer.expect("people");
    assert_eq!(answer["state"], "no_network");
    let words = answer["words"].as_str().expect("words");
    assert!(words.contains("Choose your home network"), "{words}");
    let called = machine.words("backup");
    let start = format!("restore-people {} --job ", copy());
    let job = called.strip_prefix(&start).expect("job");
    let job = job.strip_suffix(" --json").expect("form");
    assert!(job.parse::<Uuid>().is_ok(), "{job}");
}

#[tokio::test]
async fn the_view_of_the_people_is_one_read() {
    let view = json!({"copy":copy(),"people":[{"name":"Anna","folders":[]}],"present":0});
    let machine = Machine::new(&done(&view));
    let answer = machine.ask("backup-people", one()).await;
    assert_eq!(answer.expect("people"), view);
    assert_eq!(machine.words("backup"), format!("people {} --json", copy()));
}

#[tokio::test]
async fn a_view_of_the_people_that_is_not_complete_is_refused() {
    for odd in [json!({"people":[]}), json!({"people":{},"present":0})] {
        let machine = Machine::new(&done(&odd));
        assert!(machine.ask("backup-people", one()).await.is_err());
    }
    for args in [
        json!({}),
        json!({"copy":"latest"}),
        json!({"copy":copy(),"x":1}),
    ] {
        for operation in ["backup-people", "backup-people-restore"] {
            let machine = Machine::new("exit 1");
            let error = machine.ask(operation, args.clone()).await;
            let error = error.expect_err(operation).to_string();
            assert_eq!(error, "Invalid backup request.");
            assert_eq!(machine.words("backup"), "");
        }
    }
}

#[tokio::test(start_paused = true)]
async fn a_late_restore_of_people_may_still_finish() {
    let machine = Machine::new("exec sleep 5");
    let start = tokio::time::Instant::now();
    let error = machine.ask("backup-people-restore", one()).await;
    assert_eq!(error.expect_err("late").to_string(), LATE);
    assert_eq!(start.elapsed().as_secs(), 210);
}
