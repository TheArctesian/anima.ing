//! HT-441. Never run with the operator's state. The caller supplies a
//! disposable state directory and the built daemon under a delegated unit.
use super::*;
use crate::model::{address::Publication, folders, server};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use daemon_core::model_work::{
    folders::Folders,
    memory::{Held, keep::Keep},
    settings::ServerSettings,
};
use std::{collections::BTreeMap, path::PathBuf};

fn input(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(name).expect("missing physical test input"))
}

#[tokio::test]
#[ignore = "HT-441 requires a disposable delegated service, NVIDIA GPU, daemon and compatible GGUF"]
async fn contained_cuda_runner() {
    let state = input("ANIMA_TRIAL_STATE");
    folders::private_folder(&state).unwrap();
    let dirs = Folders {
        models: state.join("models"),
        runtimes: state.join("runtimes"),
        state: state.clone(),
    };
    let server_id = Uuid::now_v7();
    let copy = Uuid::now_v7();
    let node = fixture(server_id, copy);
    let mut loads = Loads::open(dirs);
    let daemon = input("ANIMA_TRIAL_DAEMON");
    loads.cuda_router(server_id, daemon.clone());
    loads.pool_release(server_id, "b13146");
    loads.publication = Publication::locate(&state, server_id, |_| {
        Some(state.to_str().unwrap().to_owned())
    });
    let routers = BTreeMap::from([(
        server_id,
        Router::new(41999, zeroize::Zeroizing::new("unused".into())).unwrap(),
    )]);
    let memory = loads.budget(100).await;
    let at = super::super::at(&routers, &memory);
    let scope = Scope::read(&loads, &at, &node).await.expect("admission");
    assets::prepare(&state, &daemon)
        .await
        .expect("pinned release");
    let started = Instant::now();
    let (mut worker, api) = worker::open(&loads, &at, &node, &scope)
        .await
        .expect("private ready worker");
    assert_eq!(
        STANDARD.decode(worker.running.key.as_str()).unwrap().len(),
        32
    );
    api.quality(copy).await.expect("tools and grounded text");
    let trial = api.benchmark(copy, started).await.expect("fixed prompts");
    worker::verified(&mut worker, &scope)
        .await
        .expect("placement and drafts");
    let entry = worker.address(server_id).unwrap();
    assert_eq!(entry.model_id, Some(copy.to_string()));
    let correct = api
        .references(copy)
        .await
        .expect("complete reference check");
    eprintln!("Measurements {trial:?} reference pass={correct}");
    server::kill(&mut worker.running).await;
    assert!(
        tokio::net::TcpStream::connect(("127.0.0.1", worker.port))
            .await
            .is_err()
    );
}

fn fixture(server_id: Uuid, copy: Uuid) -> OnNode {
    OnNode {
        server: server_id,
        model: input("ANIMA_TRIAL_GGUF"),
        projector: None,
        fit: None,
        draft_head: false,
        voice: false,
        decodes: 0,
        settings: ServerSettings {
            context_tokens: Some(4096),
            ..Default::default()
        },
        held: Held {
            copy,
            keep: Keep::default(),
            state: OnServer::Loading,
            parts: vec![],
            reserved: 0,
            used_at: 0,
            returned_unused: false,
        },
    }
}
