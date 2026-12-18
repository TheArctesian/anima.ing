use super::*;

#[tokio::test]
async fn mi7_doctor_distinguishes_startup_failures_and_stops_a_stalled_child() {
    for (script, state) in [
        ("exit 4", "signed_out"),
        ("exit 7", "unavailable"),
        ("exit 1", "failed"),
        // A reply requires a successful initialize write. Leave the child for
        // the probe to reap so a closed pipe cannot mask the malformed reply.
        (
            "read -r request && echo not-json && exec sleep 30",
            "invalid_protocol",
        ),
        ("exec sleep 30", "timed_out"),
    ] {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        let report = probe(command, Duration::from_millis(200)).await;
        assert_eq!(serde_json::to_value(report).unwrap()["state"], state);
    }
}

#[tokio::test]
async fn mi7_doctor_requires_initialization_and_tool_discovery() {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", concat!(
        "read request; ",
        "echo '{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"protocolVersion\":\"2025-06-18\",\"serverInfo\":{\"name\":\"anima\"},\"capabilities\":{\"tools\":{}}}}'; ",
        "read initialized; read listing; ",
        "echo '{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"tools\":[]}}'; ",
        "exec sleep 30"
    )]);
    let report = probe(command, Duration::from_secs(2)).await;
    assert!(matches!(report, Report::Ready { tools: 0 }), "{report:?}");
}
