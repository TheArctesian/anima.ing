use std::{fs, os::unix::fs::PermissionsExt as _, path::Path, sync::Arc};

use axum::{Json, Router, body::Bytes, http::HeaderMap, routing::post};
use serde_json::json;
use tokio::{
    io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader},
    net::UnixListener,
    sync::{Notify, oneshot},
};
use uuid::Uuid;

use super::*;
use daemon_core::source_jobs::{Action, SOCKET};

const DIGEST: &str = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const CONTROL: &str = "/var/lib/anima-link/control.sock";

#[tokio::test]
#[ignore = "requires the unused source-job socket in a disposable root Linux container"]
async fn a_private_link_upload_waits_for_the_receipt_without_blocking_a_lease_report() {
    let device = Uuid::now_v7();
    let offer = Offer {
        job: Uuid::now_v7(),
        attempt: 1,
        bytes: 3,
        archive_digest: DIGEST.to_owned(),
        manifest_digest: format!("sha256:{}", "b".repeat(64)),
    };
    let request = Request {
        device,
        origin: format!("link:sha256:{}", "a".repeat(64)),
        action: Action::Export {
            execution: Uuid::now_v7(),
            archive_digest: offer.archive_digest.clone(),
            manifest_digest: offer.manifest_digest.clone(),
        },
    };
    let control = link_owner();
    let root = source_owner(&offer);
    let dir = tempfile::tempdir().unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let socket = dir.path().join("link.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let local = HubClient::over_link(&socket, Duration::from_secs(2)).unwrap();
    let hub = Arc::new(local.bound_link(identity("a")).unwrap());
    let token = Arc::new(DaemonToken::from_random([71; 32]));
    let receipt = Receipt {
        version: 1,
        id: Uuid::now_v7(),
        device,
        artifact: offer.clone(),
    };
    let (arrived, uploaded) = oneshot::channel();
    let finish = Arc::new(Notify::new());
    let server = ack_server(listener, receipt.clone(), finish.clone(), arrived);
    check_other_hub(&local, &token).await;
    let transport = hub.clone();
    let credential = token.clone();
    let upload = tokio::spawn(async move {
        transport
            .upload_artifact(&credential, &request, &offer)
            .await
    });
    tokio::time::timeout(Duration::from_secs(3), uploaded)
        .await
        .expect("artifact did not arrive")
        .unwrap();
    let report = hub.report_work(&token, &json!({"state":"finishing"})).await;
    assert!(matches!(report, Answer::Accepted(_)));
    assert!(!upload.is_finished());
    finish.notify_one();
    assert_eq!(upload.await.unwrap(), Answer::Accepted(receipt));
    root.await.unwrap();
    server.abort();
    control.abort();
    fs::remove_file(CONTROL).unwrap();
    fs::remove_dir(Path::new(CONTROL).parent().unwrap()).unwrap();
}

fn identity(key: &str) -> super::super::link_identity::LinkIdentity {
    super::super::link_identity::LinkIdentity::parse(&format!("link:sha256:{}", key.repeat(64)))
        .unwrap()
}

async fn check_other_hub(local: &HubClient, token: &DaemonToken) {
    let different = local.bound_link(identity("c")).unwrap();
    assert_eq!(
        different
            .report_work(token, &json!({"state":"finishing"}))
            .await,
        Answer::Failed(Cause::NotTheLink)
    );
}

fn link_owner() -> tokio::task::JoinHandle<()> {
    let directory = Path::new(CONTROL).parent().unwrap();
    fs::create_dir(directory).unwrap();
    fs::set_permissions(directory, fs::Permissions::from_mode(0o700)).unwrap();
    let listener = UnixListener::bind(CONTROL).unwrap();
    let response = format!("{}\n", json!({"ok":true, "result":"a".repeat(64)}));
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut line = String::new();
            BufReader::new(&mut socket)
                .read_line(&mut line)
                .await
                .unwrap();
            assert_eq!(line.trim(), r#"{"verb":"hub.fingerprint"}"#);
            socket.write_all(response.as_bytes()).await.unwrap();
        }
    })
}

fn source_owner(offer: &Offer) -> tokio::task::JoinHandle<()> {
    let path = Path::new(SOCKET);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let listener = UnixListener::bind(path).unwrap();
    let mut line = serde_json::to_vec(&json!({"ok":true,"value":{
        "bytes":offer.bytes,"archiveDigest":offer.archive_digest,"manifestDigest":offer.manifest_digest
    }})).unwrap();
    line.extend_from_slice(b"\nabc");
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = String::new();
        BufReader::new(&mut stream)
            .read_line(&mut request)
            .await
            .unwrap();
        let request: Request = serde_json::from_str(&request).unwrap();
        assert!(
            matches!(request.action, Action::Export { archive_digest, .. } if archive_digest == DIGEST)
        );
        stream.write_all(&line).await.unwrap();
        stream.shutdown().await.unwrap();
        drop(listener);
        fs::remove_file(path).unwrap();
    })
}

fn ack_server(
    listener: UnixListener,
    receipt: Receipt,
    finish: Arc<Notify>,
    arrived: oneshot::Sender<()>,
) -> tokio::task::JoinHandle<()> {
    let arrived = Arc::new(std::sync::Mutex::new(Some(arrived)));
    let app = Router::new()
        .route(
            artifact::ROUTE,
            post(move |headers: HeaderMap, body: Bytes| {
                let receipt = receipt.clone();
                let finish = finish.clone();
                let arrived = arrived.clone();
                async move {
                    assert_eq!(headers["host"], "127.0.0.1");
                    assert_eq!(headers[artifact::JOB], receipt.artifact.job.to_string());
                    assert_eq!(headers[artifact::ARCHIVE], receipt.artifact.archive_digest);
                    assert_eq!(body, b"abc".as_slice());
                    arrived.lock().unwrap().take().unwrap().send(()).unwrap();
                    finish.notified().await;
                    Json(receipt)
                }
            }),
        )
        .route(
            "/work/v1/report",
            post(|| async {
                Json(json!({"lease":{"until":"2030-01-01T00:00:00Z"},"stop":null,"logEnd":0}))
            }),
        );
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() })
}
