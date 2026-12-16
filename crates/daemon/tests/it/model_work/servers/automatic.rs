use super::*;

fn load(device: Uuid, copy: Uuid) -> Order {
    let mut job = order(
        WorkType::ModelLoad,
        Parameters::Load {
            server: device,
            copy,
            settings: ServerSettings {
                context_tokens: Some(4096),
                ..Default::default()
            },
            reserve_bytes: None,
            keep: None,
            automatic_share: Some(100),
        },
    );
    job.actor = Actor::Hub;
    job
}

#[tokio::test]
async fn managed_router_requires_a_bound_device_and_trusted_source() {
    let root = tempfile::tempdir().unwrap();
    let mut node = node_on(root.path(), 42600..=42649);
    node.sources.sources.clear();
    let copy = Uuid::now_v7();
    assert_eq!(
        node.run(&load(SERVER, copy)).await,
        Err(Cause::MemberUnknown)
    );
    assert_eq!(
        node.run(&load(node.device, copy)).await,
        Err(Cause::RuntimeNotInstalled)
    );
    assert!(node.servers.lock().await.map.is_empty());
}

#[tokio::test]
async fn automatic_load_starts_and_reuses_a_verified_router() {
    let Some(_isolation) = contained() else {
        return;
    };
    let root = tempfile::tempdir().unwrap();
    let mut node = installed_node(root.path(), "serve", 42600);
    node.device = SERVER;
    let copy = Uuid::now_v7();
    let folder = node.folders.models.join("copies").join(copy.to_string());
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("model.gguf"), b"GGUF").unwrap();
    let job = load(SERVER, copy);
    assert_eq!(node.run(&job).await, Ok(None));
    let port = node.servers.lock().await.owned_port(SERVER).await.unwrap();
    assert_eq!(node.run(&job).await, Ok(None));
    assert_eq!(
        node.servers.lock().await.owned_port(SERVER).await,
        Some(port)
    );
    let report = node
        .run(&order(WorkType::ModelReport, Parameters::Report))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(report["servers"][0]["models"][0]["state"], "ready");
    assert_eq!(
        node.run(&order(
            WorkType::ServerStop,
            Parameters::Stop { server: SERVER }
        ))
        .await,
        Ok(None)
    );
}

#[tokio::test]
async fn disabled_or_sandboxed_work_never_installs_a_default() {
    let root = tempfile::tempdir().unwrap();
    let mut machine = node_on(root.path(), 42600..=42649);
    machine.sources = daemon_core::model_work::releases::catalog::defaults();
    machine.switch_on = false;
    let job = load(machine.device, Uuid::now_v7());
    assert_eq!(machine.run(&job).await, Err(Cause::SwitchOff));
    machine.switch_on = true;
    machine.settings.sandbox = true;
    assert_eq!(machine.run(&job).await, Err(Cause::IsolationFailed));
    assert!(machine.servers.lock().await.map.is_empty());
}

#[tokio::test]
async fn a_failed_upgrade_can_use_an_installed_approved_build_of_the_same_backend_offline() {
    let Some(_isolation) = contained() else {
        return;
    };
    let root = tempfile::tempdir().unwrap();
    let mut machine = installed_node(root.path(), "serve", 42700);
    let mut bad = target(&machine.folders, 0);
    bad.release.version = "b8300".into();
    bad.entry.version.clone_from(&bad.release.version);
    place_archive(
        archive(&[(PROGRAM, 0o755, Some(FAKE_RUNTIME.as_bytes()))]),
        &bad,
    )
    .unwrap();
    let path = machine.folders.release(&bad.release);
    std::fs::write(path.join("bin/mode"), "exit").unwrap();
    machine.sources.sources.insert(0, bad.entry);
    let copy = Uuid::now_v7();
    let folder = machine.folders.models.join("copies").join(copy.to_string());
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("model.gguf"), b"GGUF").unwrap();
    let device = machine.device;
    assert_eq!(machine.run(&load(device, copy)).await, Ok(None));
    let mut servers = machine.servers.lock().await;
    assert_eq!(servers.map.get(&device).unwrap().release, release());
    servers.stop_all().await;
}
