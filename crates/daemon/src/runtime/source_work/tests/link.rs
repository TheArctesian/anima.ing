use std::{
    fs,
    os::unix::fs::DirBuilderExt as _,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use axum::{Json, Router, routing::post};
use daemon_core::{
    source_jobs::{Action, Request, SOCKET},
    wire::Held,
};
use serde_json::Value;
use tokio::{net::UnixListener, sync::mpsc, task::JoinHandle};

use super::*;

const LINK_CONTROL: &str = "/var/lib/anima-link/control.sock";
const LINK_DATA: &str = "/var/lib/anima-daemon/link.sock";

#[tokio::test]
#[ignore = "requires the installed link and source socket paths in a disposable root Linux container"]
async fn source_work_adopts_a_public_claim_and_pauses_when_the_link_hub_changes() {
    let temporary = tempfile::tempdir().unwrap();
    let home = Home::at(temporary.path().join("daemon"));
    let device = Uuid::now_v7();
    let changed = Arc::new(AtomicBool::new(false));
    let control = relay_control(changed.clone());
    let (actions, mut root_calls) = mpsc::unbounded_channel();
    let owner = source_owner(actions);
    let mut job = job();
    job.parameters["target"] = json!(format!("linux-{}", std::env::consts::ARCH));
    let expected = job.id;
    let (claims, mut requests) = mpsc::unbounded_channel();
    let server = serve_claim(job, claims);
    let target = enrollment(&home, device);
    let mut cadence = Cadence {
        cursor: 0,
        next_claim: tokio::time::Instant::now(),
    };
    let (mut source, mut hosting, mut delivery) = (None, None, Delivery::default());
    cadence
        .tick((&mut source, &mut hosting), (&target, &home), &mut delivery)
        .await
        .unwrap();
    let claim = requests.try_recv().unwrap();
    assert_eq!(claim["device"], device.to_string());
    assert_eq!(claim["buildRecipes"], json!(["source_image_v1"]));
    assert!(matches!(
        root_calls.try_recv().unwrap().action,
        Action::Capacity
    ));
    let held = source.as_ref().unwrap().holds().unwrap();
    assert_eq!(
        held,
        [Held {
            id: expected,
            attempt: 1
        }]
    );
    assert!(matches!(
        root_calls.try_recv().unwrap().action,
        Action::Status { .. }
    ));
    assert!(matches!(
        root_calls.try_recv().unwrap().action,
        Action::Register { .. }
    ));

    changed.store(true, Ordering::SeqCst);
    cadence.next_claim = tokio::time::Instant::now();
    cadence
        .tick((&mut source, &mut hosting), (&target, &home), &mut delivery)
        .await
        .unwrap();
    assert!(requests.try_recv().is_err());
    assert!(root_calls.try_recv().is_err());
    assert_eq!(source.unwrap().holds().unwrap(), held);

    remove_sockets([
        (server, LINK_DATA),
        (control, LINK_CONTROL),
        (owner, SOCKET),
    ])
    .await;
}

fn serve_claim(job: WorkJob, claims: mpsc::UnboundedSender<Value>) -> JoinHandle<()> {
    let app = Router::new().route(
        "/work/v1/claim",
        post(move |Json(body): Json<Value>| async move {
            claims.send(body).unwrap();
            Json(job)
        }),
    );
    let listener = bind(LINK_DATA);
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() })
}

fn enrollment(home: &Home, device: Uuid) -> HubTarget {
    let origin = Origin::parse("unix:/var/lib/anima-daemon/link.sock").unwrap();
    let tokens = TokenStore::open(home);
    tokens
        .save_new(
            &Credential {
                token: DaemonToken::from_random([76; 32]),
                expires_at: Utc::now() + chrono::TimeDelta::hours(1),
                hub: origin.clone(),
            },
            device,
        )
        .unwrap();
    HubTarget {
        hub: Arc::new(HubClient::over_link(Path::new(LINK_DATA), TIMEOUT).unwrap()),
        origin,
        device,
        tokens,
        keeps_grok: Arc::default(),
    }
}

async fn remove_sockets(sockets: [(JoinHandle<()>, &str); 3]) {
    for (task, socket) in sockets {
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        fs::remove_file(socket).unwrap();
        if socket != SOCKET {
            fs::remove_dir(Path::new(socket).parent().unwrap()).unwrap();
        }
    }
}

fn bind(socket: &str) -> UnixListener {
    fs::DirBuilder::new()
        .mode(0o700)
        .create(Path::new(socket).parent().unwrap())
        .unwrap();
    UnixListener::bind(socket).unwrap()
}

fn relay_control(changed: Arc<AtomicBool>) -> JoinHandle<()> {
    let listener = bind(LINK_CONTROL);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut request = String::new();
            BufReader::new(&mut stream)
                .read_line(&mut request)
                .await
                .unwrap();
            assert_eq!(request.trim(), r#"{"verb":"hub.fingerprint"}"#);
            let key = if changed.load(Ordering::SeqCst) {
                "b"
            } else {
                "a"
            };
            let reply = format!("{}\n", json!({"ok":true,"result":key.repeat(64)}));
            stream.write_all(reply.as_bytes()).await.unwrap();
        }
    })
}

fn source_owner(actions: mpsc::UnboundedSender<Request>) -> JoinHandle<()> {
    fs::create_dir_all(Path::new(SOCKET).parent().unwrap()).unwrap();
    let listener = UnixListener::bind(SOCKET).unwrap();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut request = String::new();
            BufReader::new(&mut stream)
                .read_line(&mut request)
                .await
                .unwrap();
            let request: Request = serde_json::from_str(&request).unwrap();
            assert_eq!(request.origin, format!("link:sha256:{}", "a".repeat(64)));
            let reply = if matches!(request.action, Action::Capacity) {
                json!({"ok":true,"value":{"enabled":true,"available":true,
                    "repositories":"example/sample","privateCheckout":true,
                    "free":{"slots":1,"memoryBytes":1_073_741_824,"diskBytes":24 * 1024_u64.pow(3)}}})
            } else {
                json!({"ok":false})
            };
            actions.send(request).unwrap();
            stream
                .write_all(format!("{reply}\n").as_bytes())
                .await
                .unwrap();
        }
    })
}
