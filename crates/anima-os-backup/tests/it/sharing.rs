//! The program that shares folders gets the keys on its standard input only.
use std::fs;

use anima_os_backup::work::{People as _, SharingProgram};
use serde_json::json;

use crate::fake::Fake;

#[test]
fn a_request_is_in_no_argument_and_no_environment() {
    let fake =
        Fake::new(r#"cat > "$here/input"; echo '{"version":1,"ok":true,"data":{"state":"off"}}'"#);
    let program = SharingProgram(fake.path("restic"));
    let request = json!({"action": "restore-people", "record": "PLANTED-KEY"});
    assert_eq!(program.ask(&request).unwrap()["state"], "off");
    let input = fs::read_to_string(fake.path("input")).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&input).unwrap(),
        request
    );
    assert_eq!(fake.arguments(), "request\n");
    let environment = fs::read_to_string(fake.path("environment")).unwrap();
    assert!(!environment.contains("PLANTED-KEY"));
}
