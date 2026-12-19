use axum::{
    Extension, Json, Router,
    extract::Path,
    http::{HeaderMap, header},
    response::IntoResponse as _,
    routing::{get, post},
};
use std::{
    path::Path as LocalPath,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use tokio::net::TcpListener;

use super::signed_in;

const JOB: &str = "0190a000-0000-7000-8002-000000000001";
const RECEIPT: &str = "0190a000-0000-7000-8002-000000000002";
const SHA256: &str = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[tokio::test]
async fn source_download_publishes_only_verified_bytes_to_a_new_file() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new().route("/builds/v1/source-artifacts/{job}/{attempt}", get(archive));
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("source.oci");
    let rejected = download(&origin, &path, "1").await;
    assert_ne!(rejected.code, 0, "{rejected:?}");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
    let accepted = download(&origin, &path, "2").await;
    assert_eq!(accepted.code, 0, "{accepted:?}");
    assert_eq!(std::fs::read(&path).unwrap(), b"abc");
    let record: serde_json::Value = serde_json::from_str(&accepted.stdout).unwrap();
    assert_eq!(record["artifact"]["receipt"], RECEIPT);
    assert_eq!(record["artifact"]["archiveDigest"], SHA256);
    let conflict = download(&origin, &path, "1").await;
    assert_eq!(conflict.code, 6, "{conflict:?}");
    assert_eq!(std::fs::read(&path).unwrap(), b"abc");
    server.abort();
}

async fn download(origin: &str, path: &LocalPath, attempt: &str) -> crate::kit::Outcome {
    signed_in()
        .run(&[
            "project",
            "build",
            "download",
            JOB,
            attempt,
            "--output",
            path.to_str().unwrap(),
            "--hub",
            origin,
            "--json",
        ])
        .await
}

async fn archive(
    Path((job, attempt)): Path<(String, String)>,
    headers: HeaderMap,
) -> impl axum::response::IntoResponse {
    assert_eq!(job, JOB);
    assert_eq!(
        headers[header::AUTHORIZATION],
        "Bearer login-token-for-project-tests"
    );
    let bytes = if attempt == "1" { "bad" } else { "abc" };
    (
        [
            ("content-length", "3"),
            ("anima-artifact-job", JOB),
            ("anima-artifact-attempt", &attempt),
            ("anima-artifact-receipt", RECEIPT),
            ("anima-artifact-archive", SHA256),
            ("anima-artifact-manifest", SHA256),
        ],
        bytes,
    )
        .into_response()
}

#[tokio::test]
async fn source_image_inspection_requires_the_same_job_and_attempt() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new().route(
        "/builds/v1/source-artifacts/{job}/{attempt}/image",
        get(image),
    );
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let accepted = inspect(&origin, "2").await;
    assert_eq!(accepted.code, 0, "{accepted:?}");
    let result: serde_json::Value = serde_json::from_str(&accepted.stdout).unwrap();
    assert_eq!(result["receipt"], RECEIPT);
    assert_eq!(result["image"]["digest"], SHA256);
    assert_eq!(result["image"]["platforms"][0]["architecture"], "amd64");
    let mismatched = inspect(&origin, "1").await;
    assert_ne!(mismatched.code, 0, "{mismatched:?}");
    assert!(!mismatched.stdout.contains(SHA256));
    server.abort();
}

async fn inspect(origin: &str, attempt: &str) -> crate::kit::Outcome {
    signed_in()
        .run(&[
            "project",
            "build",
            "inspect-image",
            JOB,
            attempt,
            "--hub",
            origin,
            "--json",
        ])
        .await
}

async fn image(
    Path((job, _)): Path<(String, u32)>,
    headers: HeaderMap,
) -> axum::Json<serde_json::Value> {
    assert_eq!(job, JOB);
    assert_eq!(
        headers[header::AUTHORIZATION],
        "Bearer login-token-for-project-tests"
    );
    axum::Json(serde_json::json!({
        "job": JOB, "attempt": 2, "receipt": RECEIPT, "archiveDigest": SHA256,
        "image": {"digest": SHA256, "mediaType": "application/vnd.oci.image.manifest.v1+json",
          "platforms": [{"os": "linux", "architecture": "amd64"}]}
    }))
}

#[tokio::test]
async fn source_image_publication_binds_confirmation_and_the_returned_reference() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let calls = Arc::new(AtomicUsize::new(0));
    let router = Router::new()
        .route(
            "/builds/v1/source-artifacts/{job}/{attempt}/publish",
            post(publish),
        )
        .layer(Extension(Arc::clone(&calls)));
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let accepted = publish_command(&origin, "2", true).await;
    assert_eq!(accepted.code, 0, "{accepted:?}");
    let result: serde_json::Value = serde_json::from_str(&accepted.stdout).unwrap();
    let reference = format!("registry.example.invalid/builds/private@{SHA256}");
    assert_eq!(
        result,
        serde_json::json!({
            "job": JOB, "attempt": 2, "receipt": RECEIPT,
            "imageDigest": SHA256, "reference": reference,
        })
    );
    let human = publish_command(&origin, "2", false).await;
    assert_eq!(human.code, 0, "{human:?}");
    assert_compose_field(&human.stdout, &reference);
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    for attempt in ["3", "4", "5", "6", "7", "8", "9", "10", "11", "12"] {
        let refused = publish_command(&origin, attempt, attempt == "3").await;
        assert_ne!(refused.code, 0, "{refused:?}");
        assert_eq!(refused.stdout, "");
        assert!(!refused.stderr.contains("credential-marker"));
    }
    server.abort();
}

fn assert_compose_field(output: &str, reference: &str) {
    let line = output
        .lines()
        .find_map(|line| line.strip_prefix("Compose"))
        .unwrap()
        .trim();
    assert_eq!(line, format!(r#"image: "{reference}""#));
    assert!(output.contains(JOB) && output.contains(RECEIPT));
    assert!(output.contains("pull access") && output.contains("approve deployment separately"));
    assert!(!output.contains("login-token-for-project-tests"));
    let file = format!("services:\n  app:\n    {line}\n");
    compose_rules::check_portable(&file, "").unwrap();
    let document = compose_rules::read_document(&file).unwrap();
    let service = document.get("services").unwrap().get("app").unwrap();
    assert_eq!(service.get("image").unwrap().text(), Some(reference));
}

async fn publish_command(origin: &str, attempt: &str, json: bool) -> crate::kit::Outcome {
    let mut args = vec![
        "project",
        "build",
        "publish-image",
        JOB,
        attempt,
        "--receipt",
        RECEIPT,
        "--digest",
        SHA256,
        "--hub",
        origin,
    ];
    if json {
        args.push("--json");
    }
    signed_in().run(&args).await
}

async fn publish(
    Extension(calls): Extension<Arc<AtomicUsize>>,
    Path((job, attempt)): Path<(String, u32)>,
    headers: HeaderMap,
    Json(input): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    use serde_json::json;
    calls.fetch_add(1, Ordering::Relaxed);
    assert_eq!(job, JOB);
    assert_eq!(
        headers[header::AUTHORIZATION],
        "Bearer login-token-for-project-tests"
    );
    assert_eq!(input, json!({"receipt":RECEIPT, "imageDigest":SHA256}));
    let reference = match attempt {
        3 => "registry.example.invalid/builds/private:latest".to_owned(),
        4 => format!("[::1]:5000/private@{SHA256}"),
        5 => format!("registry.example.invalid/{}@{SHA256}", "a".repeat(512)),
        6 => format!("registry.example.invalid/../private@{SHA256}"),
        7 => format!("credential-marker@registry.example.invalid/private@{SHA256}"),
        8 => format!("registry.example.invalid:99999/private@{SHA256}"),
        _ => format!("registry.example.invalid/builds/private@{SHA256}"),
    };
    let mut result = json!({
        "job": JOB, "attempt": attempt, "receipt": RECEIPT,
        "imageDigest": SHA256, "reference": reference,
    });
    match attempt {
        9 => result["receipt"] = json!(JOB),
        10 => result["attempt"] = json!(2),
        11 => result["job"] = json!(RECEIPT),
        12 => result["imageDigest"] = json!(format!("sha256:{}", "a".repeat(64))),
        _ => {}
    }
    Json(result)
}
