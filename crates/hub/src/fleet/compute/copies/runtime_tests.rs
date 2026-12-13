//! The runtime of a model server from a `model_report`, and when a validated copy reads as downloaded again (K11
//! Sections 8 and 11; RTC-007).

use serde_json::{Value, json};
use uuid::Uuid;

use super::model::RuntimeRelease;
use super::rules::changed;
use super::runtimes::of_report;

const SERVER: &str = "0192f6aa-0000-7000-8000-000000000001";
const OTHER: &str = "0192f6aa-0000-7000-8000-000000000002";

fn done(installed: &Value) -> Value {
    json!({ "id": Uuid::nil(), "attempt": 1, "state": "done", "result": { "outcome": "succeeded",
        "model": { "at": "2026-11-28T10:00:00Z", "installed": installed, "servers": [
            { "server": SERVER, "runtime": "llama_server", "state": "ready" },
            { "server": OTHER, "runtime": "ollama", "state": "ready" }] } } })
}

fn release(version: Option<&str>, backend: Option<&str>) -> RuntimeRelease {
    RuntimeRelease {
        runtime: "llama_server".to_owned(),
        version: version.map(str::to_owned),
        backend: backend.map(str::to_owned),
    }
}

#[test]
fn rtc_007_a_server_takes_the_one_installed_release_of_its_runtime() {
    let one = json!([{ "runtime": "llama_server", "version": "b8100", "backend": "cuda" }]);
    let servers = of_report(&done(&one)).expect("a model report");
    assert_eq!(
        servers.len(),
        1,
        "a runtime that the hub does not know is left out"
    );
    assert_eq!(servers[0].server.to_string(), SERVER);
    assert_eq!(servers[0].release, release(Some("b8100"), Some("cuda")));

    let two = json!([{ "runtime": "llama_server", "version": "b8100", "backend": "cuda" },
        { "runtime": "llama_server", "version": "b8200", "backend": "cuda" }]);
    let servers = of_report(&done(&two)).expect("a model report");
    assert_eq!(
        servers[0].release,
        release(None, None),
        "two releases name no version"
    );

    let bad = json!([{ "runtime": "llama_server", "version": "b 81", "backend": "cuda" }]);
    let servers = of_report(&done(&bad)).expect("a model report");
    assert_eq!(
        servers[0].release,
        release(None, None),
        "a version that is not a word"
    );
}

#[test]
fn rtc_007_only_a_done_model_report_gives_the_servers() {
    let one = json!([{ "runtime": "llama_server", "version": "b8100", "backend": "cuda" }]);
    let mut running = done(&one);
    running["state"] = json!("running");
    assert_eq!(of_report(&running), None);
    let copy = json!({ "id": Uuid::nil(), "attempt": 1, "state": "done", "result": { "outcome": "succeeded",
        "model": { "copy": Uuid::nil(), "copyState": "validated", "bytes": 1, "files": 1 } } });
    assert_eq!(of_report(&copy), None);
}

#[test]
fn cmp_006_a_different_version_or_backend_ends_the_validation() {
    let then = release(Some("b8100"), Some("cuda"));
    assert!(!changed(Some(&then), Some(&then)));
    assert!(changed(
        Some(&then),
        Some(&release(Some("b8200"), Some("cuda")))
    ));
    assert!(changed(
        Some(&then),
        Some(&release(Some("b8100"), Some("vulkan")))
    ));
    assert!(
        !changed(Some(&then), Some(&release(None, None))),
        "an unknown version is no evidence of a change"
    );
    assert!(!changed(None, Some(&then)));
    assert!(!changed(Some(&then), None));
}

#[test]
fn offload_validation_is_specific_to_the_serving_engine() {
    let mut report = done(&json!([{"runtime":"llama_server","version":"b8100","backend":"cuda"}]));
    report["result"]["model"]["servers"][0]["models"] = json!([{"engine":"magnitude-0.3.29"}]);
    let worker = of_report(&report).unwrap().remove(0).release;
    assert_eq!(worker, release(Some("magnitude-0.3.29"), Some("cuda")));
    for router in [release(Some("b8100"), Some("cuda")), release(None, None)] {
        assert!(changed(Some(&worker), Some(&router)));
        assert!(changed(Some(&router), Some(&worker)));
    }
    assert!(!changed(Some(&worker), Some(&worker)));
}
