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
