//! "Public ports" (contract K10 Section 6.4.2, version 0.7): the member of the file and the rule
//! of what the program reports (OD-HOST-43, SF-391).

use serde_json::json;

use crate::{
    control::public::check,
    settings::{NotPublic, PublicPort, SettingsFault, may_be_public, read},
};

const APPLICATION: &str = "0190a000-0000-7000-8009-000000000001";

fn file(public: &str) -> String {
    format!(
        r#"{{
  "version": 1,
  "manageApplications": null,
  "allContainers": false,
  "openToNetwork": false,
  "hubMayDeleteVolumes": false,
  "adoptedProjects": [],
  "protected": [],
  "registriesWithLogin": [],
  "limits": {{ "memoryBytes": null, "processes": 512, "processorBillionths": null, "stopSeconds": 30, "freeDiskBytes": 10737418240 }},
  "labelPrefixes": []{public}
}}"#
    )
}

#[test]
fn k10_6_4_2_a_file_before_version_0_7_has_no_public_port() {
    assert_eq!(read(&file("")).unwrap().public_ports, []);
}

#[test]
fn k10_6_4_2_a_repeated_pair_is_one_entry() {
    let entry = format!(r#"{{ "application": "{APPLICATION}", "port": 8080 }}"#);
    let text = file(&format!(r#", "publicPorts": [{entry}, {entry}]"#));
    assert_eq!(
        read(&text).unwrap().public_ports,
        [PublicPort {
            application: APPLICATION.to_owned(),
            port: 8080
        }]
    );
}

#[test]
fn k10_6_4_2_an_entry_of_a_wrong_shape_is_refused() {
    for entry in [
        r#"{ "application": "photos", "port": 8080 }"#.to_owned(),
        format!(r#"{{ "application": "{APPLICATION}", "port": 0 }}"#),
        format!(r#"{{ "application": "{APPLICATION}", "port": 70000 }}"#),
        format!(r#"{{ "application": "{APPLICATION}", "port": 80, "name": "x" }}"#),
    ] {
        let text = file(&format!(r#", "publicPorts": [{entry}]"#));
        assert_eq!(
            read(&text),
            Err(SettingsFault::ValueNotPermitted),
            "{entry}"
        );
    }
}

#[test]
fn k10_6_4_2_the_ports_of_sessions_and_of_anima_are_never_public() {
    for port in [22, 5900, 3389, 4822, 8443, 41641, 3478, 0] {
        assert!(!may_be_public(port), "{port}");
    }
    assert!(may_be_public(8080));
}

fn form(published: u16, source: &str) -> serde_json::Value {
    json!({ "services": { "web": {
        "ports": [{ "target": 80, "published": published, "host_ip": "127.0.0.1" }],
        "volumes": [{ "type": "bind", "source": source }],
    }}})
}

#[test]
fn k10_6_4_2_an_entry_counts_only_for_a_port_that_the_final_form_publishes() {
    let engine = "/run/docker.sock";
    assert_eq!(check(&form(8080, "/srv/a"), 8080, engine), Ok(()));
    assert_eq!(
        check(&form(8080, "/srv/a"), 8081, engine),
        Err(NotPublic::NotPublished)
    );
    assert_eq!(
        check(&json!({}), 8080, engine),
        Err(NotPublic::NotInstalled)
    );
}

#[test]
fn k10_6_4_2_an_application_that_holds_the_socket_of_the_engine_is_never_reported() {
    let engine = "/run/docker.sock";
    for source in [
        engine,
        "/var/run/docker.sock",
        "/run/podman/podman.sock",
        "/run",
        "/run/",
        "/",
    ] {
        assert_eq!(
            check(&form(8080, source), 8080, engine),
            Err(NotPublic::HoldsEngine)
        );
    }
}

#[test]
fn k10_6_4_2_a_mount_in_the_short_form_is_read_as_holding_the_engine() {
    let mut form = form(8080, "/srv/a");
    form["services"]["web"]["volumes"] = json!(["/run/docker.sock:/x"]);
    assert_eq!(
        check(&form, 8080, "/run/docker.sock"),
        Err(NotPublic::HoldsEngine)
    );
}
