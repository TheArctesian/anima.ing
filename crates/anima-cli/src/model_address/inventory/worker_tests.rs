//! The local worker may receive only its own copy on the engine the Hub selected.
use super::*;
use crate::model_address::hub::{Node, Route};
use serde_json::{Value, json};
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};

fn entry(copy: Uuid) -> Value {
    json!({"server":Uuid::now_v7(),"runtime":"rustingstrata","port":41100,
        "modelId":copy,"key":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        "tree":{"cgroup":"/sys/fs/cgroup/fixture"},
        "copies":[{"copy":copy,"load":"ready"}]})
}

#[test]
fn rustingstrata_accepts_only_the_single_canonical_copy_id() {
    let copy = Uuid::parse_str("0192f6aa-0000-7000-8000-000000000011").unwrap();
    let valid = |v| serde_json::from_value::<Server>(v).unwrap().valid_target();
    assert!(valid(entry(copy)));
    assert!(!valid(entry(Uuid::nil())));
    for (name, value) in [
        ("runtime", json!("llama_server")),
        ("runtime", json!("magnitude")),
        ("modelId", json!(null)),
        ("modelId", json!(Uuid::now_v7())),
        ("modelId", json!(copy.simple().to_string())),
        ("modelId", json!(copy.to_string().to_uppercase())),
        ("copies", json!([])),
        (
            "copies",
            json!([{"copy":copy,"load":"ready"},{"copy":copy,"load":"active"}]),
        ),
    ] {
        let mut altered = entry(copy);
        altered[name] = value;
        assert!(!valid(altered));
    }
}

fn save(folder: &Path, file: &str, value: &Value) {
    let dest = File::options()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(folder.join(file))
        .unwrap();
    serde_json::to_writer(dest, value).unwrap();
}

#[test]
fn rustingstrata_route_and_receipt_must_agree_with_the_private_inventory() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
    let device = Uuid::now_v7();
    let copy = Uuid::now_v7();
    let server = entry(copy);
    let written = chrono::Utc::now();
    let mut route = Route {
        engine: "llama.cpp".to_owned(),
        copy,
        server: serde_json::from_value(server["server"].clone()).unwrap(),
        node: Node {
            id: device,
            name: "fixture".to_owned(),
        },
        choice: "loaded".to_owned(),
        resolved: None,
    };
    save(
        path,
        "servers.json",
        &json!({"version":1,"device":device,"written":written,"servers":[server]}),
    );
    assert_eq!(
        for_copy(path, 7342, &route).err().unwrap().code,
        Refusal::BUSY.code
    );
    route.engine = "rustingstrata".to_owned();
    let stamp = json!({"server":route.server,"load":Uuid::now_v7(),"engine":"rustingstrata","backend":"cuda",
        "release":"1.8.5","context":4096,"localLayers":40,"peerLayers":0,"peer":null});
    let read = |dispatch: Value| {
        save(
            path,
            "placements.json",
            &json!({"version":1,"device":device,"written":written,
            "copies":{(copy.to_string()):dispatch}}),
        );
        for_copy(path, 7342, &route).unwrap()
    };
    let verified = read(stamp.clone());
    assert_eq!(verified.engine(), "rustingstrata");
    assert_eq!(verified.model_id, Some(copy.to_string()));
    assert!(verified.dispatch.is_some());
    for (key, val) in [
        ("engine", json!("magnitude")),
        ("release", json!("1.8.6")),
        ("backend", json!("vulkan")),
        ("peer", json!(Uuid::now_v7())),
        ("peerLayers", json!(1)),
        ("server", json!(Uuid::now_v7())),
    ] {
        let mut altered = stamp.clone();
        altered[key] = val;
        assert!(read(altered).dispatch.is_none());
    }
}
