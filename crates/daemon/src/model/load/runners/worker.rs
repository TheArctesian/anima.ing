//! One private CUDA worker per trial or admitted resident. Server supervision
//! owns the process tree, listener checks and shutdown on every exit path.
use super::pressure;
use super::{At, Loads, OnNode, Router, Scope, assets};
use crate::model::{
    folders,
    magnitude::Resident,
    server::{self, Launch},
    supervise,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use daemon_core::model_work::loopback::Verdict;
use std::{path::Path, time::Duration};
use uuid::Uuid;
use zeroize::Zeroizing;

fn path(p: &Path) -> Option<String> {
    Some(p.to_str()?.to_owned())
}

fn launch(
    loads: &Loads,
    node: &OnNode,
    scope: &Scope,
    (root, port): (&Path, u16),
) -> Option<Launch> {
    let mut bytes = Zeroizing::new([0u8; 32]);
    getrandom::fill(bytes.as_mut()).ok()?;
    let key = Zeroizing::new(STANDARD.encode(bytes.as_slice()));
    let cache = loads.folders.state.join("rustingstrata/cuda");
    folders::private_below(&loads.folders.state, Path::new("rustingstrata/cuda")).ok()?;
    let temporary = root.join("tmp");
    let environment = vec![
        ("STRATA_API_KEY".into(), key.to_string()),
        ("STRATA_NVRTC".into(), path(&root.join("libnvrtc.so.12"))?),
        ("CUDA_CACHE_PATH".into(), path(&cache)?),
        ("STRATA_CUBIN_CACHE_DIR".into(), path(&cache)?),
        ("HOME".into(), path(root)?),
        ("TMPDIR".into(), path(&temporary)?),
        ("PATH".into(), "/usr/bin:/bin".into()),
    ];
    let arguments = vec![
        "serve".into(),
        "--model".into(),
        path(&node.model)?,
        "--alias".into(),
        node.held.copy.to_string(),
        "--addr".into(),
        format!("127.0.0.1:{port}"),
        "--threads".into(),
        std::thread::available_parallelism()
            .ok()?
            .get()
            .min(12)
            .to_string(),
        "--gpu".into(),
        "--backend".into(),
        "cuda".into(),
        "--ctx".into(),
        "4096".into(),
        "--no-webui".into(),
        "--arena".into(),
        "--chunk".into(),
        "1024".into(),
        "--mtp".into(),
        scope.drafts.to_string(),
        "--cache-ram".into(),
        "0".into(),
        "--vram-margin".into(),
        scope.margin.to_string(),
        "--max-ram".into(),
        ((scope.ram >> 20) - 2048).to_string(),
    ];
    Some(Launch {
        program: root.join("rustingstrata-linux-x86_64"),
        arguments,
        environment,
        state: loads.folders.state.clone(),
        temporary,
        ring: root.join("output.log"),
        key,
        place: root.to_owned(),
        server: Uuid::now_v7(),
        launcher: loads.cuda.get(&node.server)?.clone(),
    })
}

fn proposed(output: &str) -> bool {
    output.lines().any(|line| {
        let line = line.to_ascii_lowercase();
        line.split_once("mtp drafts accepted ")
            .or_else(|| line.split_once("mtp accepted "))
            .and_then(|(_, rest)| rest.split_whitespace().next()?.split_once('/'))
            .is_some_and(
                |(a, b)| matches!((a.parse::<u64>(),b.parse::<u64>()),(Ok(n),Ok(d)) if d>0 && n<=d),
            )
    })
}

pub(super) async fn verified(worker: &mut Resident, scope: &Scope) -> Option<()> {
    let log = folders::read_private(
        worker.root.path(),
        "",
        "output.log",
        crate::model::ring::RING_BYTES,
    )
    .ok()?;
    let used = pressure::used(worker.running.leader.pid).await?;
    if pressure::host(worker.running.leader.pid)? > scope.ram {
        return None;
    }
    let status = supervise::verdict_of(&mut worker.running, worker.port).await;
    (status == (Verdict::Loopback, true)
        && used > 0
        && used <= scope.gpu
        && proposed(&String::from_utf8_lossy(&log)) == (scope.drafts > 0))
        .then_some(())
}

fn require<T>(value: Option<T>, stage: &'static str) -> Option<T> {
    if value.is_none() {
        tracing::debug!(stage, "Private worker could not qualify");
        #[cfg(test)]
        eprintln!("Worker failed at {stage}");
    }
    value
}

async fn start(loads: &Loads, at: &At<'_>, node: &OnNode, scope: &Scope) -> Option<Resident> {
    let state = loads.folders.state.clone();
    let root = tokio::task::spawn_blocking(move || assets::install(&state))
        .await
        .ok()?
        .ok()?;
    let port = server::free_port(server::PORTS)?;
    let plan = launch(loads, node, scope, (root.path(), port))?;
    let mut running = require(server::spawn(&plan).await.ok(), "launch")?;
    let group = running.cgroup.as_ref()?;
    require(pressure::limit(group, scope.ram), "host budget")?;
    loop {
        match supervise::verdict_of(&mut running, port).await {
            (Verdict::Loopback, true) => break,
            (Verdict::Loopback, false) => tokio::time::sleep(Duration::from_millis(200)).await,
            _ => return None,
        }
    }
    let copy = node.held.copy;
    Some(Resident {
        copy,
        model: copy.to_string(),
        port,
        running,
        parent: at.routers.get(&node.server)?.key.clone(),
        root,
        strata: true,
    })
}

pub(super) async fn open(
    loads: &Loads,
    at: &At<'_>,
    node: &OnNode,
    scope: &Scope,
) -> Option<(Resident, Router)> {
    let mut worker = require(start(loads, at, node, scope).await, "listener")?;
    let api = Router::new(worker.port, worker.running.key.clone())?;
    let ready = async {
        require(api.require_auth().await, "authentication")?;
        require(api.smoke(worker.copy).await, "generation")?;
        require(api.draft_test(worker.copy).await, "repeat")?;
        require(
            api.validate_split(worker.copy).await.then_some(()),
            "validation",
        )
    };
    let pid = worker.running.leader.pid;
    let monitor = pressure::watch(pid, scope);
    tokio::select! {
        ok = ready => ok?,
        () = monitor => return require(None, "pressure"),
    }
    require(verified(&mut worker, scope).await, "placement and drafts")?;
    Some((worker, api))
}

#[test]
fn flags_alone_never_establish_drafting() {
    assert!(proposed("MTP drafts accepted 3/6 (50%)"));
    assert!(!proposed("--mtp 2"));
    assert!(!proposed("MTP drafts accepted 0/0"));
}
