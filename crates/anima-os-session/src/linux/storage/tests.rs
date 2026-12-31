use super::*;
use serde_json::json;

fn saved_report() -> Value {
    json!({"schema":1,"readAt":"2026-12-29T00:00:00Z","protection":{"state":"none","canLose":0},
        "drives":[{"id":"d1","model":null,"serial":null,"bytes":100,"role":"unused","bus":"sata",
        "health":"unknown","reason":null,"healthAt":null,"temperatureC":null}]})
}

fn saved_usage() -> Value {
    json!({"schema":1,"readAt":"2026-12-29T00:00:00Z","total":10,"free":4,
        "kinds":[{"kind":"apps","bytes":6,"estimated":false}],"notMeasured":[]})
}

#[test]
fn a_saved_reading_passes_whole_with_its_age_and_null_means_not_read_yet() {
    type Check = fn(Value) -> Result<Value>;
    let reads: [(Check, Value); 2] = [(drives, saved_report()), (usage, saved_usage())];
    for (check, saved) in reads {
        let mut passed = check(saved.clone()).expect("reading");
        let age = passed.as_object_mut().expect("members").remove("age");
        assert!(age.is_some_and(|age| age["state"].is_string()));
        assert_eq!(passed, saved);
        assert_eq!(check(Value::Null).expect("none yet"), Value::Null);
    }
}

#[test]
fn a_reading_is_stale_after_its_timer_missed_two_runs() {
    let hours_ago = |hours| (Utc::now() - TimeDelta::hours(hours)).to_rfc3339();
    let state = |mut saved: Value, hours, check: fn(Value) -> Result<Value>| {
        saved["readAt"] = json!(hours_ago(hours));
        check(saved).expect("reading")["age"].clone()
    };
    assert_eq!(state(saved_report(), 12, drives)["state"], "known");
    let old = state(saved_report(), 14, drives);
    assert_eq!(old["state"], "stale");
    assert!(old["seconds"].as_i64().is_some_and(|age| age >= 14 * 3600));
    assert_eq!(state(saved_usage(), 2, usage)["state"], "known");
    assert_eq!(state(saved_usage(), 4, usage)["state"], "stale");
    for check in [
        (saved_report(), drives as fn(_) -> _),
        (saved_usage(), usage),
    ] {
        assert_eq!(state(check.0, -2, check.1), json!({"state":"unknown"}));
    }
}

#[test]
fn a_report_of_another_form_is_refused() {
    let mut later = saved_report();
    later["schema"] = json!(2);
    assert!(drives(later).is_err());
    let mut odd = saved_report();
    odd["drives"][0]["health"] = json!("splendid");
    assert!(drives(odd).is_err());
    assert!(usage(json!({"schema":2,"total":1,"free":1,"kinds":[]})).is_err());
    assert!(usage(json!({"schema":1})).is_err());
}

#[tokio::test]
async fn the_reads_take_no_arguments() {
    for operation in ["data-volumes", "drives", "usage", "folders"] {
        let refused = dispatch(operation, &json!({"path":"/etc"})).await;
        assert!(matches!(
            refused,
            Err(Error::Refused("Invalid storage request."))
        ));
    }
}

/// No machine that runs this test has the folder program at its installed place.
#[tokio::test]
async fn the_list_of_folders_says_that_an_older_system_has_none() {
    let error = dispatch("folders", &json!({})).await;
    assert_eq!(
        error.expect_err("absent").to_string(),
        "This version of Anima OS does not have shared folders."
    );
}
