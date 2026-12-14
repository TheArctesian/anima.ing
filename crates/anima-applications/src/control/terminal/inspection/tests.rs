use super::{Inspection, permitted_network, plain_volume};

/// The part of `FORMAT` that `isolated()` reads, as Docker 29.9.2 printed it for
/// `docker create postgres:17` with no option.
const DEFAULT: &str = r#"{"id":"a","name":"/demo-db-1","running":true,"workspace":false,
    "project":"demo","service":"db","image":"postgres:17","user":"","folder":null,
    "config_hash":null,"final_form":null,"isolated":true,"network":"bridge","ipc":"private",
    "security":null,
    "masked":["/proc/acpi","/proc/asound","/proc/interrupts","/proc/kcore","/proc/keys",
        "/proc/latency_stats","/proc/sched_debug","/proc/scsi","/proc/timer_list",
        "/proc/timer_stats","/sys/devices/virtual/powercap","/sys/firmware"],
    "read_only":["/proc/bus","/proc/fs","/proc/irq","/proc/sys","/proc/sysrq-trigger"],
    "annotations":null,"cgroup":"","cgroupns":"private","cgroup_parent":"","runtime":"runc",
        "sysctls":null,"ulimits":null,"oom_score_adj":0,"networks":{"bridge":{}},"mounts":[{"Type":"tmpfs","Destination":"/tmp"}]}"#;

fn inspection(changes: &[(&str, serde_json::Value)]) -> Inspection {
    let mut value: serde_json::Value = serde_json::from_str(DEFAULT).expect("fixture");
    for (field, change) in changes {
        value[*field] = change.clone();
    }
    serde_json::from_value(value).expect("inspection")
}

#[test]
fn def_systempaths_a_container_made_with_no_option_is_isolated() {
    assert!(inspection(&[]).isolated());
    let empty_annotations = serde_json::json!({});
    assert!(inspection(&[("annotations", empty_annotations)]).isolated());
}

#[test]
fn def_systempaths_a_container_with_systempaths_unconfined_is_refused() {
    // Docker 29.9.2, `docker create --security-opt systempaths=unconfined`: the option
    // is not kept in `SecurityOpt`; the engine empties both lists instead.
    let unconfined = inspection(&[
        ("security", serde_json::json!([])),
        ("masked", serde_json::json!([])),
        ("read_only", serde_json::json!([])),
    ]);
    assert!(!unconfined.isolated());
}

#[test]
fn def_systempaths_each_required_path_is_needed() {
    let fixture: serde_json::Value = serde_json::from_str(DEFAULT).expect("fixture");
    for field in ["masked", "read_only"] {
        let paths = fixture[field].as_array().expect("list").clone();
        for missing in &paths {
            let rest: Vec<_> = paths
                .iter()
                .filter(|path| *path != missing)
                .cloned()
                .collect();
            let isolated = inspection(&[(field, serde_json::Value::Array(rest))]).isolated();
            let optional = matches!(
                missing.as_str(),
                Some("/proc/interrupts" | "/sys/devices/virtual/powercap")
            );
            assert_eq!(isolated, optional, "{field} without {missing}");
        }
        assert!(
            !inspection(&[(field, serde_json::Value::Null)]).isolated(),
            "{field}"
        );
    }
}

#[test]
fn def_systempaths_annotations_and_a_shared_cgroup_are_refused() {
    let annotated = serde_json::json!({"run.oci.keep_original_groups": "1"});
    assert!(!inspection(&[("annotations", annotated)]).isolated());
    let shared = serde_json::json!("container:traefik");
    assert!(!inspection(&[("cgroup", shared)]).isolated());
}

#[test]
fn def_systempaths_a_field_that_the_format_does_not_name_is_refused() {
    let mut value: serde_json::Value = serde_json::from_str(DEFAULT).expect("fixture");
    value["masked_paths"] = serde_json::json!([]);
    assert!(serde_json::from_value::<Inspection>(value).is_err());
}

#[test]
fn def_systempaths_engine_limits_and_a_different_runtime_are_refused() {
    for (field, value) in [
        (
            "ulimits",
            serde_json::json!([{"Name": "rtprio", "Soft": 99, "Hard": 99}]),
        ),
        ("oom_score_adj", serde_json::json!(-1000)),
        ("cgroup_parent", serde_json::json!("/")),
        (
            "sysctls",
            serde_json::json!({"net.ipv4.ip_unprivileged_port_start": "0"}),
        ),
        ("runtime", serde_json::json!("nvidia")),
        ("cgroupns", serde_json::json!("host")),
    ] {
        assert!(
            !inspection(&[(field, value.clone())]).isolated(),
            "{field} {value}"
        );
    }
    let accepted = inspection(&[
        ("ulimits", serde_json::json!([])),
        ("sysctls", serde_json::json!({})),
        ("oom_score_adj", serde_json::json!(500)),
        ("cgroupns", serde_json::json!("")),
    ]);
    assert!(accepted.isolated());
}

#[test]
fn def_systempaths_a_missing_limit_is_refused() {
    for field in ["runtime", "cgroupns", "cgroup_parent", "oom_score_adj"] {
        let mut value: serde_json::Value = serde_json::from_str(DEFAULT).expect("fixture");
        value.as_object_mut().expect("object").remove(field);
        assert!(
            serde_json::from_value::<Inspection>(value).is_err(),
            "{field}"
        );
    }
}

#[test]
fn def_systempaths_a_local_volume_with_options_or_of_a_different_owner_is_refused() {
    // The reads of `VOLUME_FORMAT` that Docker 29.9.2 gave for a volume of the image and for
    // `docker volume create --opt type=none --opt o=bind --opt device=/ demo_root`.
    let anonymous =
        br#"{"driver":"local","options":null,"labels":{"com.docker.volume.anonymous":""}}"#;
    let bind_root =
        br#"{"driver":"local","options":{"device":"/","o":"bind","type":"none"},"labels":null}"#;
    assert!(plain_volume(anonymous, false));
    assert!(plain_volume(
        br#"{"driver":"local","options":{},"labels":null}"#,
        true
    ));
    assert!(!plain_volume(bind_root, true));
    assert!(!plain_volume(
        br#"{"driver":"local","options":null,"labels":null}"#,
        false
    ));
    assert!(!plain_volume(
        br#"{"driver":"rexray","options":null,"labels":null}"#,
        true
    ));
    assert!(!plain_volume(br#"{"driver":"local","labels":null}"#, true));
    assert!(!plain_volume(br#"{"driver":"local","options":null}"#, true));
    assert!(!plain_volume(b"not json", true));
}

#[test]
fn def_systempaths_a_network_is_none_its_own_project_or_bridge_with_no_project() {
    // The reads of `NETWORK_FORMAT` that Docker 29.9.2 gave.
    let bridge = br#"{"name":"bridge","driver":"bridge","options":{"com.docker.network.bridge.default_bridge":"true","com.docker.network.bridge.name":"docker0"},"project":""}"#;
    let none = br#"{"name":"none","driver":"null","options":{},"project":""}"#;
    let own = br#"{"name":"demo_default","driver":"bridge","options":{},"project":"demo"}"#;
    // The default `bridge` of `DEFAULT`: permitted only with no Compose project.
    assert!(permitted_network(bridge, "bridge", None));
    assert!(!permitted_network(bridge, "bridge", Some("demo")));
    assert!(permitted_network(none, "none", Some("demo")));
    assert!(permitted_network(own, "demo_default", Some("demo")));
    assert!(!permitted_network(own, "demo_default", Some("other")));
    assert!(!permitted_network(own, "demo_default", None));
    assert!(!permitted_network(own, "other_default", Some("demo")));
}

#[test]
fn def_systempaths_a_network_with_options_or_another_driver_is_refused() {
    let routed = br#"{"name":"demo_routed","driver":"bridge","options":{"com.docker.network.bridge.gateway_mode_ipv4":"routed"},"project":"demo"}"#;
    assert!(!permitted_network(routed, "demo_routed", Some("demo")));
    for driver in ["macvlan", "ipvlan", "host", "overlay", "null"] {
        let read =
            format!(r#"{{"name":"demo_lan","driver":"{driver}","options":null,"project":"demo"}}"#);
        assert!(
            !permitted_network(read.as_bytes(), "demo_lan", Some("demo")),
            "{driver}"
        );
    }
    let host = br#"{"name":"host","driver":"host","options":{},"project":""}"#;
    assert!(!permitted_network(host, "host", None));
    assert!(!permitted_network(
        br#"{"name":"demo_default","driver":"bridge","project":"demo"}"#,
        "demo_default",
        Some("demo")
    ));
    assert!(!permitted_network(b"[]", "demo_default", Some("demo")));
}
