use super::*;
use serde_json::json;
use uuid::Uuid;

#[test]
fn persisted_runtime_budget_bounds_the_worker_unit_without_changing_legacy_receipts() {
    let sandbox: Sandbox = serde_json::from_value(json!({
        "schema":1,"rootDirectory":"/nix/store/test-root","path":"/nix/store/test-tools/bin",
        "rootlesskit":"/nix/store/test-tools/bin/rootlesskit",
        "certificates":"/nix/store/test-ca","workerUser":"anima-builder"
    }))
    .unwrap();
    let id = Uuid::from_u128(1);
    let receipt = json!({
        "schema":1,"id":id,"context":id,"workspace":id,"generation":0,
        "resources":{"memory_bytes":536_870_912,"cpu_millis":500,"tasks":128},
        "phase":"launching","source_digest":null,"strategy":null,"result":null
    });
    for (seconds, expected) in [(None, 3900), (Some(30), 30), (Some(7200), 3900)] {
        let mut receipt = receipt.clone();
        if let Some(seconds) = seconds {
            receipt["seconds"] = json!(seconds);
        }
        let restored: store::Attempt = serde_json::from_value(receipt).unwrap();
        let arguments = sandbox
            .arguments(&restored, Path::new("/persist/test-source"))
            .unwrap();
        let limits: Vec<_> = arguments
            .iter()
            .filter(|arg| arg.starts_with("--property=RuntimeMaxSec="))
            .collect();
        assert_eq!(
            limits,
            vec![&format!("--property=RuntimeMaxSec={expected}")]
        );
    }
}

fn launched_properties() -> Vec<String> {
    let sandbox: Sandbox = serde_json::from_value(json!({
        "schema":1,"rootDirectory":"/nix/store/test-root","path":"/nix/store/test-tools/bin",
        "rootlesskit":"/nix/store/test-tools/bin/rootlesskit",
        "certificates":"/nix/store/test-ca","workerUser":"anima-builder"
    }))
    .unwrap();
    let id = Uuid::from_u128(2);
    let attempt: store::Attempt = serde_json::from_value(json!({
        "schema":1,"id":id,"context":id,"workspace":id,"generation":0,
        "resources":{"memory_bytes":536_870_912,"cpu_millis":500,"tasks":128},
        "phase":"launching","source_digest":null,"strategy":null,"result":null
    }))
    .unwrap();
    sandbox
        .arguments(&attempt, Path::new("/persist/test-source"))
        .unwrap()
        .into_iter()
        .filter_map(|argument| argument.strip_prefix("--property=").map(str::to_owned))
        .collect()
}

fn property<'a>(properties: &'a [String], name: &str) -> Vec<&'a str> {
    let prefix = format!("{name}=");
    properties
        .iter()
        .filter_map(|line| line.strip_prefix(&prefix))
        .collect()
}

#[test]
fn os3_r16_a_build_cannot_reach_host_loopback_through_slirp() {
    let properties = launched_properties();
    let denied = property(&properties, "IPAddressDeny");
    assert_eq!(denied.len(), 1);
    let denied: Vec<_> = denied[0].split_ascii_whitespace().collect();
    // slirp4netns connects from the host: 0.0.0.0 and loopback name host services such as sshd.
    for host in [
        "127.0.0.0/8",
        "0.0.0.0/8",
        "::1/128",
        "::/128",
        "::ffff:0:0/96",
    ] {
        assert!(denied.contains(&host), "{host} must be denied");
    }
    for private in ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "fc00::/7"] {
        assert!(denied.contains(&private), "{private} must stay denied");
    }
}

#[test]
fn os3_r16_a_build_sees_only_the_id_map_wrappers() {
    let properties = launched_properties();
    let read_only = property(&properties, "BindReadOnlyPaths");
    assert_eq!(read_only.len(), 1);
    let paths: Vec<_> = read_only[0].split_ascii_whitespace().collect();
    let wrappers: Vec<_> = paths
        .iter()
        .filter(|path| path.starts_with("/run/wrappers"))
        .collect();
    assert_eq!(
        wrappers,
        [
            &"/run/wrappers/bin/newuidmap",
            &"/run/wrappers/bin/newgidmap"
        ],
        "sudo, su and passwd must not be visible to a build"
    );
}
