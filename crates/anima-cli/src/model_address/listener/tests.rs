use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use bytes::Bytes;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::*;
use crate::hub::{Origin, Token};

const MODEL: &str = "validated-model";
const ROUTER_KEY: &str = "fixture-caller-key";
const CREDENTIAL: &str = "anima-ma-fixture";
const RUNTIME_KEY: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

#[derive(Clone)]
struct RouteFixture {
    device: Uuid,
    runtime: Uuid,
    copy: Uuid,
    routes: Arc<AtomicUsize>,
}

async fn fake_hub(
    State(fixture): State<RouteFixture>,
    headers: hyper::HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    assert_eq!(
        headers["authorization"].to_str().unwrap(),
        format!("Bearer {CREDENTIAL}")
    );
    let data = match body["operationName"].as_str().unwrap() {
        "ModelAddressKey" => {
            json!({ "modelAddressKey": { "version": 1, "value": ROUTER_KEY, "previousEndsAt": null } })
        }
        "ModelAddressModels" => json!({ "modelAddressModels": [{
            "id": MODEL, "created": 17, "anima": {
                "alias": null, "capabilities": ["chat"], "contextLength": 4096,
                "variants": [{
                    "tag": "test", "quantisation": "Q4", "sizeBytes": 128,
                    "copies": [{ "node": { "id": fixture.device, "name": "fixture-device" },
                        "runtime": "llama_server", "copyState": "validated", "load": "ready" }]
                }]
            }
        }] }),
        "RouteModelRequest" => {
            assert_eq!(
                body["variables"],
                json!({ "model": MODEL, "node": null, "wait": 0 })
            );
            fixture.routes.fetch_add(1, Ordering::SeqCst);
            json!({ "routeModelRequest": {
                "node": { "id": fixture.device, "name": "fixture-device" },
                "copy": fixture.copy, "server": fixture.runtime, "choice": "loaded",
            } })
        }
        _ => panic!("unexpected model address operation"),
    };
    Json(json!({ "data": data }))
}

async fn fake_model(
    State((copy, release)): State<(Uuid, Arc<tokio::sync::Notify>)>,
    headers: hyper::HeaderMap,
    Json(body): Json<Value>,
) -> axum::response::Response {
    assert_eq!(
        headers["authorization"].to_str().unwrap(),
        format!("Bearer {RUNTIME_KEY}")
    );
    assert_eq!(body["model"], copy.to_string());
    assert_eq!(
        body["messages"],
        json!([{ "role": "user", "content": "A private prompt" }])
    );
    let first = format!(
        "data: {}\n\n",
        json!({ "model": copy, "choices": [{"delta": {"content": "hello"}}] })
    );
    let chunks = futures_util::stream::unfold(
        (Some(first), release, false),
        |(first, release, done)| async move {
            if let Some(first) = first {
                return Some((
                    Ok::<_, io::Error>(Bytes::from(first)),
                    (None, release, done),
                ));
            }
            if done {
                return None;
            }
            release.notified().await;
            let tail = Bytes::from_static(b"data: {\"choices\":[],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":1}}\n\ndata: [DONE]\n\n");
            Some((Ok(tail), (None, release, true)))
        },
    );
    Response::builder()
        .header(CONTENT_TYPE, "text/event-stream")
        .body(axum::body::Body::from_stream(chunks))
        .unwrap()
}

fn write_inventory(path: &std::path::Path, fixture: &RouteFixture, port: u16) {
    use std::io::Write as _;

    std::fs::DirBuilder::new().mode(0o700).create(path).unwrap();
    let pid = std::process::id();
    let ps = std::process::Command::new("/bin/ps")
        .args(["-p", &pid.to_string(), "-o", "lstart="])
        .output()
        .unwrap();
    let started = String::from_utf8(ps.stdout).unwrap();
    let data = json!({ "version": 1, "device": fixture.device, "written": "2026-12-04T00:00:00Z", "servers": [{
        "server": fixture.runtime, "runtime": "llama_server", "port": port, "key": RUNTIME_KEY,
        "tree": { "processes": [{ "pid": pid, "started": started.trim() }] },
        "copies": [{ "copy": fixture.copy, "load": "ready" }]
    }] });
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path.join("servers.json"))
        .unwrap();
    file.write_all(data.to_string().as_bytes()).unwrap();
}

async fn fixture_server() -> TcpListener {
    for port in 41_000..42_000 {
        if let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await {
            return listener;
        }
    }
    panic!("no test model server port available");
}

fn assert_runtime_ready(port: u16) {
    use std::io::{Read as _, Write as _};

    // The model server must answer independently of the gateway's native probes.
    let mut stream = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    assert!(reply.starts_with("HTTP/1.1 404"), "{reply}");
}

struct LocalChat {
    fixture: RouteFixture,
    release: Arc<tokio::sync::Notify>,
    temp: tempfile::TempDir,
    port: u16,
    tasks: Vec<tokio::task::JoinHandle<()>>,
    executor: Option<tokio::runtime::Runtime>,
}

impl Drop for LocalChat {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
        if let Some(executor) = self.executor.take() {
            executor.shutdown_background();
        }
    }
}

async fn local_chat() -> LocalChat {
    let fixture = RouteFixture {
        device: Uuid::now_v7(),
        runtime: Uuid::now_v7(),
        copy: Uuid::now_v7(),
        routes: Arc::default(),
    };
    let registry = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let origin = Origin::parse(&format!("http://{}", registry.local_addr().unwrap())).unwrap();
    let hub = Hub::new(origin, Token::new(Zeroizing::new(CREDENTIAL.to_owned()))).unwrap();
    let hub_app = Router::new()
        .route("/graphql", post(fake_hub))
        .with_state(fixture.clone());
    let hub_task = tokio::spawn(async move {
        axum::serve(registry, hub_app).await.unwrap();
    });

    let mut local = LocalChat {
        fixture,
        release: Arc::new(tokio::sync::Notify::new()),
        temp: tempfile::tempdir().unwrap(),
        port: 0,
        tasks: vec![hub_task],
        executor: None,
    };
    local.executor = Some(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap(),
    );
    let runtime_app = Router::new()
        .route("/v1/chat/completions", post(fake_model))
        .with_state((local.fixture.copy, Arc::clone(&local.release)));
    let (ready, received) = tokio::sync::oneshot::channel();
    let runtime_task = local.executor.as_ref().unwrap().spawn(async move {
        let runtime = fixture_server().await;
        ready.send(runtime.local_addr().unwrap().port()).unwrap();
        axum::serve(runtime, runtime_app).await.unwrap();
    });
    local.tasks.push(runtime_task);
    let runtime_port = received.await.unwrap();
    assert_runtime_ready(runtime_port);

    let inventory = local.temp.path().join("model-address");
    write_inventory(&inventory, &local.fixture, runtime_port);
    let address = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = address.local_addr().unwrap().port();
    let service = ModelAddress::new(hub, port, inventory)
        .await
        .unwrap_or_else(|_| panic!("fixture key refused"));
    let address_task = tokio::spawn(async move {
        serve(address, None, service).await.unwrap();
    });
    local.tasks.push(address_task);
    local.port = port;
    local
}

fn chat_request(client: &reqwest::Client, base: &str) -> reqwest::RequestBuilder {
    let input = json!({ "model": MODEL, "stream": true, "messages": [{ "role": "user", "content": "A private prompt" }] });
    client
        .post(format!("{base}/v1/chat/completions"))
        .bearer_auth(ROUTER_KEY)
        .header(CONTENT_TYPE, "application/json")
        .body(input.to_string())
}

#[tokio::test]
async fn authenticated_local_request_streams_before_the_runtime_finishes() {
    let local = local_chat().await;
    let fixture = &local.fixture;
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap();
    let base = format!("http://127.0.0.1:{}", local.port);
    let denied = chat_request(&client, &base)
        .header("origin", "https://untrusted.invalid")
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    assert_eq!(fixture.routes.load(Ordering::SeqCst), 0);

    let catalog = client
        .get(format!("{base}/v1/models"))
        .bearer_auth(ROUTER_KEY)
        .send()
        .await
        .unwrap();
    let catalog = serde_json::from_str::<Value>(&catalog.text().await.unwrap()).unwrap();
    let model = &catalog["data"][0];
    assert_eq!(model["id"], MODEL);
    assert_eq!(model["object"], "model");
    assert_eq!(model["owned_by"], "anima");
    assert_eq!(model["created"], 17);
    assert_eq!(model["anima"]["contextLength"], 4096);
    assert_eq!(
        model["anima"]["variants"][0]["copies"][0]["copyState"],
        "validated"
    );
    let mut reply = chat_request(&client, &base).send().await.unwrap();
    assert_eq!(
        reply.status(),
        StatusCode::OK,
        "{}",
        reply.text().await.unwrap()
    );
    assert_eq!(
        reply.headers()["anima-copy"].to_str().unwrap(),
        fixture.copy.to_string()
    );

    let first = timeout(Duration::from_secs(5), first_event(&mut reply))
        .await
        .unwrap();
    assert!(first.contains("hello") && first.contains(MODEL));
    assert!(!first.contains(&fixture.copy.to_string()));
    local.release.notify_one();
    let tail = reply.text().await.unwrap();
    assert!(tail.contains("[DONE]"));
    assert!(!tail.contains("prompt_tokens"));
    assert_eq!(fixture.routes.load(Ordering::SeqCst), 1);
}

async fn first_event(reply: &mut reqwest::Response) -> String {
    let mut bytes = Vec::new();
    while let Some(chunk) = reply.chunk().await.unwrap() {
        bytes.extend_from_slice(&chunk);
        if bytes.ends_with(b"\n\n") {
            break;
        }
    }
    String::from_utf8(bytes).unwrap()
}
