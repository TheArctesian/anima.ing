//! The reading of the `update` member of a batch (K8 Section 8.1).

use daemon_core::wire::BatchUpdate;

use super::version;
use crate::fleet::rollout::{Cause, Outcome, Said, Target, Try, said};

fn member(json: &str) -> BatchUpdate {
    serde_json::from_str(json).unwrap()
}

#[test]
fn the_example_of_k8_is_read_into_the_facts_of_the_rules() {
    let update = member(
        r#"{ "target": "linux-x86_64", "switch": "on", "previous": "0.2.3", "busy": false,
             "last": { "version": "0.3.0", "result": "rolled_back", "cause": "no_check", "tries": 1 } }"#,
    );
    assert_eq!(
        said(&update),
        Said {
            target: Some(Target::LinuxX8664),
            switch_on: true,
            previous: Some(version("0.2.3")),
            busy: false,
            last: Some(Try {
                version: version("0.3.0"),
                outcome: Outcome::RolledBack(Cause::NoCheck),
                tries: 1,
            }),
        }
    );
}

#[test]
fn a_target_or_a_cause_that_this_hub_does_not_know_names_no_release_and_failed() {
    let update = member(
        r#"{ "target": "linux-aarch64", "switch": "off", "busy": true,
             "last": { "version": "0.3.0", "result": "refused", "cause": "a_new_cause", "tries": 2 } }"#,
    );
    let read = said(&update);
    assert_eq!(read.target, None);
    assert!(!read.switch_on);
    assert!(read.busy);
    assert_eq!(read.previous, None);
    assert_eq!(
        read.last.map(|tried| tried.outcome),
        Some(Outcome::Refused(Cause::Failed))
    );
}

#[test]
fn a_version_text_that_is_not_a_release_names_no_previous_version_and_no_try() {
    let update = member(
        r#"{ "target": "darwin-universal", "switch": "on", "previous": "0.2.3-dev", "busy": false,
             "last": { "version": "unknown", "result": "installed", "tries": 1 } }"#,
    );
    let read = said(&update);
    assert_eq!(read.target, Some(Target::DarwinUniversal));
    assert_eq!(read.previous, None);
    assert_eq!(read.last, None);
}
