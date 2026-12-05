use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;

use anima_daemon::config::home::Home;
use anima_daemon::model::tree;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use daemon_core::model_work::order::Parameters;
use daemon_core::wire::WorkType;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{SERVER, contained, installed_node, order, start};

#[tokio::test]
async fn only_a_verified_live_server_appears_in_the_private_address_list() {
    let Some(_isolation) = contained() else {
        return;
    };
    let root = tempfile::tempdir().expect("a folder");
    let home = Home::at(root.path().join("daemon"));
    home.ensure().expect("a private daemon home");
    let path = home.dir().join("model-address/servers.json");
    anima_daemon::model::folders::private_folder(path.parent().expect("the directory"))
        .expect("a private directory");
    let outside = root.path().join("sentinel");
    std::fs::write(&outside, b"sentinel").expect("a sentinel");
    std::os::unix::fs::symlink(&outside, &path).expect("an old symlink");

    let device = Uuid::now_v7();
    let fixture = installed_node(home.dir(), "loopback", 41_400);
    let mut node = anima_daemon::runtime::model_work::node(&home, device, |name| {
        (name == "ANIMA_DAEMON_HOME").then(|| home.dir().to_string_lossy().into_owned())
    })
    .expect("a daemon with a private model address");
    node.sources = fixture.sources;
    node.launcher = fixture.launcher;
    node.ports = fixture.ports;
    node.sweep().expect("the initial sweep");
    assert_eq!(std::fs::read(&outside).expect("the sentinel"), b"sentinel");
    assert_eq!(server_list(&path)["servers"], json!([]));

    assert_eq!(node.run(&start()).await, Ok(None));
    let leader = node.servers.lock().await.map[&SERVER]
        .running
        .as_ref()
        .expect("a leader")
        .0
        .leader
        .clone();
    assert_publication(&path, &leader, device);
    let stop = order(WorkType::ServerStop, Parameters::Stop { server: SERVER });
    assert_eq!(node.run(&stop).await, Ok(None));
    assert_eq!(server_list(&path)["servers"], json!([]));
}

fn server_list(path: &Path) -> Value {
    let folder =
        std::fs::metadata(path.parent().expect("a private directory")).expect("the directory");
    assert_eq!(folder.permissions().mode() & 0o7777, 0o700);
    assert_eq!(folder.uid(), rustix::process::geteuid().as_raw());
    let metadata = std::fs::symlink_metadata(path).expect("the published list");
    assert!(metadata.is_file());
    assert_eq!(metadata.permissions().mode() & 0o7777, 0o600);
    assert_eq!(metadata.uid(), rustix::process::geteuid().as_raw());
    serde_json::from_slice(&std::fs::read(path).expect("the private file")).expect("a full list")
}

fn assert_publication(path: &Path, leader: &tree::Identity, device: Uuid) {
    let list = server_list(path);
    assert_eq!(list["version"], json!(1));
    assert_eq!(list["device"], json!(device));
    assert!(
        list["written"]
            .as_str()
            .is_some_and(|time| chrono::DateTime::parse_from_rfc3339(time).is_ok())
    );
    let servers = list["servers"].as_array().expect("servers");
    assert_eq!(servers.len(), 1);
    let server = &servers[0];
    assert_eq!(server["server"], json!(SERVER));
    assert_eq!(server["runtime"], json!("llama_server"));
    assert!(
        server["port"]
            .as_u64()
            .is_some_and(|port| (41_400..=41_449).contains(&port))
    );
    assert!(
        server["key"]
            .as_str()
            .and_then(|key| STANDARD.decode(key).ok())
            .is_some_and(|key| key.len() == 32)
    );
    assert_eq!(server["copies"], json!([]));
    #[cfg(target_os = "linux")]
    {
        let path = Path::new(
            server["tree"]["cgroup"]
                .as_str()
                .expect("the server cgroup"),
        );
        let members = tree::linux::members(path).expect("the verified tree");
        assert!(members.contains(leader));
    }
    #[cfg(not(target_os = "linux"))]
    assert!(server["tree"]["processes"].as_array().is_some_and(|rows| {
        rows.contains(&json!({ "pid": leader.pid, "started": leader.start }))
    }));
}
