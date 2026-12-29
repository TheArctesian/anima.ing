use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

#[cfg(not(target_os = "linux"))]
use super::tree::Process;
use super::*;

fn key(byte: u8) -> Zeroizing<String> {
    Zeroizing::new(STANDARD.encode([byte; 32]))
}

fn server(id: Uuid, generation: u8) -> Server {
    #[cfg(target_os = "linux")]
    let tree = Tree::Linux {
        cgroup: "/sys/fs/cgroup/test".into(),
    };
    #[cfg(not(target_os = "linux"))]
    let tree = Tree::Mac {
        processes: vec![Process {
            pid: 123,
            started: "fixture".to_owned(),
        }],
    };
    Server {
        id,
        runtime: "llama_server",
        model_id: None,
        worker: None,
        release: String::new(),
        backend: String::new(),
        port: 41_400,
        key: key(generation),
        tree,
        copies: Vec::new(),
    }
}

#[test]
fn a_load_outliving_a_server_generation_does_not_publish_in_the_next_one() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let home = crate::config::home::Home::at(root.path().join("daemon"));
    home.ensure().expect("a private home");
    let publication = Publication::locate(home.dir(), Uuid::now_v7(), |name| {
        (name == crate::config::home::HOME_VARIABLE)
            .then(|| home.dir().to_string_lossy().into_owned())
    })
    .expect("the publication");
    let path = address::file(Some(home.dir()), None).expect("the server list path");
    let read = || {
        let list: Value =
            serde_json::from_slice(&std::fs::read(&path).expect("a list")).expect("a list");
        list["servers"][0]["copies"].clone()
    };
    let id = Uuid::now_v7();
    let copy = Uuid::now_v7();
    publication.server(id, Some(server(id, 1)));
    publication.load((id, &key(1)), copy, OnServer::Loading);
    assert_eq!(read(), json!([{ "copy": copy, "load": "loading" }]));
    publication.server(id, Some(server(id, 2)));
    publication.load((id, &key(1)), copy, OnServer::Ready);
    assert_eq!(read(), json!([]));
    publication.load((id, &key(2)), copy, OnServer::Ready);
    assert_eq!(read(), json!([{ "copy": copy, "load": "ready" }]));
    publication.load((id, &key(2)), copy, OnServer::Unloading);
    assert_eq!(read(), json!([{ "copy": copy, "load": "unloading" }]));
    publication.forget(id, copy);
    assert_eq!(read(), json!([]));
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn worker_is_bound_to_its_router_generation_and_removed_on_unload() {
    let root = tempfile::tempdir().unwrap();
    let home = crate::config::home::Home::at(root.path().join("daemon"));
    home.ensure().unwrap();
    let publication = Publication::locate(home.dir(), Uuid::now_v7(), |name| {
        (name == crate::config::home::HOME_VARIABLE)
            .then(|| home.dir().to_string_lossy().into_owned())
    })
    .unwrap();
    let path = address::file(Some(home.dir()), None).unwrap();
    let read = || {
        serde_json::from_slice::<Value>(&std::fs::read(&path).unwrap()).unwrap()["servers"][0]
            .clone()
    };
    let id = Uuid::now_v7();
    let copy = Uuid::now_v7();
    let worker = || {
        let mut entry = server(id, 3);
        entry.model_id = Some("local:qwen:123".into());
        entry.port = 41401;
        entry.runtime = "magnitude";
        entry
    };
    publication.server(id, Some(server(id, 1)));
    assert!(!publication.worker((id, &key(2)), copy, worker()));
    assert!(publication.worker((id, &key(1)), copy, worker()));
    publication.load((id, &key(1)), copy, OnServer::Active);
    assert_eq!(read()["port"], 41401);
    assert_eq!(read()["copies"][0]["load"], "active");
    assert_eq!(read()["modelId"], "local:qwen:123");
    publication.forget(id, copy);
    assert_eq!(read()["runtime"], "llama_server");
    assert_eq!(read()["copies"], json!([]));
    assert!(publication.worker((id, &key(1)), copy, worker()));
    publication.server(id, Some(server(id, 2)));
    assert_eq!(read()["runtime"], "llama_server");
    assert!(read().get("modelId").is_none());
}

/// The fixture has a private model-state and a pulled copy in `models/copies/<uuid>`.
/// Use a fresh directory, the built daemon and a delegated user scope.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[ignore = "requires one NVIDIA GPU, a delegated cgroup, the built daemon and a sparse model larger than the test budget"]
#[tokio::test]
async fn smoke_live_offload() {
    use crate::model::load::{Ask, At, Router, Shared};
    use daemon_core::model_work::{folders::Folders, memory::Memory};
    let root = std::path::PathBuf::from(std::env::var("ANIMA_TEST_MAGNITUDE_HOME").unwrap());
    let launcher = std::path::PathBuf::from(std::env::var("ANIMA_TEST_DAEMON").unwrap());
    let dirs = Folders {
        state: root.join("model-state"),
        runtimes: root.join("runtimes"),
        models: root.join("models"),
    };
    let home = crate::config::home::Home::at(root.join("daemon"));
    home.ensure().unwrap();
    let publication = Publication::locate(home.dir(), Uuid::now_v7(), |name| {
        (name == crate::config::home::HOME_VARIABLE)
            .then(|| home.dir().to_string_lossy().into_owned())
    })
    .unwrap();
    let id = Uuid::now_v7();
    let copy = Uuid::parse_str("0192f6aa-0000-7000-8000-000000000002").unwrap();
    publication.server(id, Some(server(id, 1)));
    let shared = Shared::open(dirs).publishing(Some(publication));
    let mut loads = shared.for_load().await.unwrap();
    loads.cuda_router(id, launcher);
    let routers = BTreeMap::from([(id, Router::new(41400, key(1)).unwrap())]);
    let at = At {
        routers: &routers,
        usable: &BTreeMap::from([(Memory::Main, 8 << 30)]),
        now: crate::model::load::now(),
    };
    let ask = Ask {
        server: id,
        copy,
        settings: &daemon_core::model_work::settings::ServerSettings::default(),
        reserve_bytes: None,
        keep: None,
        voice: false,
    };
    loads.load(&at, &ask).await.expect("automatic load");
    let path = address::file(Some(home.dir()), None).unwrap();
    let read = || serde_json::from_slice::<Value>(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(read()["servers"][0]["runtime"], "magnitude");
    loads.load(&at, &ask).await.expect("reuse");
    loads.unload(&at, id, copy).await.expect("stop");
    assert_eq!(read()["servers"][0]["runtime"], "llama_server");
}
