//! Explicitly trusted same-user loopback runtimes. Caller IDs only select a configured port.
use super::{OLLAMA, STUDIO, context, local_metadata, query};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::timeout;

pub(super) fn configured(value: &str) -> Option<Vec<u16>> {
    let mut ports = Vec::new();
    for field in value.split(',') {
        let port = field.parse::<u16>().ok()?;
        if field != port.to_string()
            || port < 1024
            || matches!(port, OLLAMA | STUDIO)
            || ports.len() == 8
            || ports.contains(&port)
        {
            return None;
        }
        ports.push(port);
    }
    Some(ports)
}

pub(super) fn environment() -> Vec<u16> {
    std::env::var("ANIMA_LOCAL_MODEL_PORTS")
        .ok()
        .and_then(|value| configured(&value))
        .unwrap_or_default()
}

pub(super) fn resolve<'a>(rest: &'a str, allowed: &[u16]) -> Option<(u16, &'a str)> {
    let (field, name) = rest.split_once('/')?;
    let port = allowed.iter().find(|p| p.to_string() == field)?;
    (rest.len() + "@local/".len() <= 255
        && name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:/-".contains(&b))
        && !name.contains("://"))
    .then_some((*port, name))
}

pub(super) fn echoes(value: &Value, key: &str) -> bool {
    match value {
        Value::String(s) => s.contains(key),
        Value::Object(map) => map.iter().any(|(k, v)| k.contains(key) || echoes(v, key)),
        Value::Array(rows) => rows.iter().any(|v| echoes(v, key)),
        _ => false,
    }
}

fn row(port: u16, model: &Value) -> Option<Value> {
    let name = model["id"].as_str()?;
    let rest = format!("{port}/{name}");
    resolve(&rest, &[port])?;
    if !local_metadata(model)
        || model["object"].as_str().is_some_and(|kind| kind != "model")
        || model["type"]
            .as_str()
            .is_some_and(|kind| !matches!(kind, "llm" | "vlm" | "chat"))
        || name.to_ascii_lowercase().contains(":cloud")
        || name.to_ascii_lowercase().contains("-cloud")
    {
        return None;
    }
    let maximum = context::tokens(&model["max_context_length"]);
    let active = context::tokens(&model["context_length"]);
    Some(json!({
        "id":format!("@local/{rest}"), "runtime":format!("OpenAI-compatible · 127.0.0.1:{port}"),
        "context":context::effective(active, maximum), "maxContext":maximum,
        "loaded":model["loaded"].as_bool(), "capabilities":model["capabilities"]
    }))
}

pub(super) async fn models(port: u16) -> Vec<Value> {
    let Some(list) = query(port, "/v1/models", None).await else {
        return vec![];
    };
    rows(port, &list)
}

fn rows(port: u16, list: &Value) -> Vec<Value> {
    list["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| row(port, m))
        .take(128)
        .collect()
}

pub(super) async fn inventory() -> Vec<Value> {
    futures_util::future::join_all(
        super::endpoints::ports()
            .into_iter()
            .map(|port| timeout(Duration::from_secs(5), models(port))),
    )
    .await
    .into_iter()
    .filter_map(Result::ok)
    .flatten()
    .collect()
}

#[test]
fn local_agent_custom_selection_requires_an_explicit_loopback_port() {
    let allowed = configured("8080,9090").unwrap();
    let model = "8080/org/model:7b";
    assert_eq!(resolve(model, &allowed), Some((8080, "org/model:7b")));
    assert_eq!(resolve(model, &[]), None);
    for invalid in [
        "",
        "0",
        "80",
        "1234",
        "11434",
        "8080,8080",
        "08080",
        "8080,65536",
        "8080,",
        "example.com:8080",
        "http://127.0.0.1:8080",
        "1024,1025,1026,1027,1028,1029,1030,1031,1032",
    ] {
        assert_eq!(configured(invalid), None, "{invalid}");
    }
    for invalid in [
        "8081/model",
        "08080/model",
        "8080/",
        "8080/host\nname",
        "8080/http://host",
        "8080/model?x",
        "8080/../foo",
        "8080/model#fragment",
    ] {
        assert_eq!(resolve(invalid, &allowed), None, "{invalid}");
    }
}

#[test]
fn local_agent_custom_rows_exclude_cloud_and_unrelated_models() {
    for model in [
        json!({"id":"name","type":"embeddings"}),
        json!({"id":"name","cloud":true}),
        json!({"id":"name","remote_host":"external"}),
        json!({"id":"name:cloud"}),
        json!({"id":"model-cloud:7b"}),
        json!({"id":"a".repeat(255)}),
    ] {
        assert!(row(8080, &model).is_none());
    }
}

#[tokio::test]
async fn local_agent_custom_inventory_uses_an_uncredentialed_models_request() {
    use http_body_util::{BodyExt as _, Full};
    use hyper::{Request, Response, body::Incoming, server::conn::http1, service::service_fn};
    use hyper_util::rt::TokioIo;
    use std::{convert::Infallible, net::Ipv4Addr};

    let server = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let port = server.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        let (stream, _) = server.accept().await.unwrap();
        http1::Builder::new()
            .serve_connection(
                TokioIo::new(stream),
                service_fn(|req: Request<Incoming>| async move {
                    assert_eq!(req.uri(), "/v1/models");
                    assert_eq!(req.method(), "GET");
                    for header in ["authorization", "x-api-key", "cookie"] {
                        assert!(!req.headers().contains_key(header));
                    }
                    Ok::<_, Infallible>(Response::new(Full::new(hyper::body::Bytes::from_static(
                        br#"{"data":[{"id":"org/demo","object":"model","context_length":4096}]}"#,
                    ))))
                }),
            )
            .await
            .unwrap();
    });
    let (reply, _guard) = timeout(
        Duration::from_secs(8),
        super::transport::exchange(port, "/v1/models", None, |_| Ok(None)),
    )
    .await
    .unwrap()
    .unwrap();
    let bytes = reply.into_body().collect().await.unwrap().to_bytes();
    let rows = rows(port, &serde_json::from_slice(&bytes).unwrap());
    task.await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], format!("@local/{port}/org/demo"));
    assert_eq!(rows[0]["context"], 4096);
}
