use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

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
