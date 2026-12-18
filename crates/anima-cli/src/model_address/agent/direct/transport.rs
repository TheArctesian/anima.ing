//! One direct request on the same socket whose peer we verified.
use super::{OLLAMA, Refusal, STUDIO, custom, endpoints, peer};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::{Method, Request, Response, body::Bytes, header::HeaderValue};
use hyper_util::rt::TokioIo;
use serde_json::Value;
use std::net::Ipv4Addr;
use tokio::net::TcpStream;

pub(super) async fn request(
    port: u16,
    path: &str,
    data: Option<Value>,
) -> Result<Response<hyper::body::Incoming>, Refusal> {
    let (reply, mut guard) = connected(port, path, data).await?;
    guard.abort = None;
    Ok(reply)
}

// Management holds this guard through the last progress frame. Even when
// Ollama stalls, cancelling the request closes the underlying socket.
pub(super) struct Connection {
    abort: Option<tokio::task::AbortHandle>,
    credential: Option<HeaderValue>,
}

impl Drop for Connection {
    fn drop(&mut self) {
        if let Some(handle) = &self.abort {
            handle.abort();
        }
    }
}

pub(super) async fn connected(
    port: u16,
    path: &str,
    data: Option<Value>,
) -> Result<(Response<hyper::body::Incoming>, Connection), Refusal> {
    exchange(port, path, data, endpoints::authorization).await
}

pub(super) async fn exchange(
    port: u16,
    path: &str,
    data: Option<Value>,
    lookup: impl FnOnce(u16) -> Result<Option<HeaderValue>, endpoints::Failure> + Send + 'static,
) -> Result<(Response<hyper::body::Incoming>, Connection), Refusal> {
    let method = if data.is_some() {
        Method::POST
    } else {
        Method::GET
    };
    send(port, (method, path), data, lookup).await
}

pub(super) async fn delete_tag(path: &str, body: Value) -> Result<(), Refusal> {
    let (_reply, _guard) = send(
        OLLAMA,
        (Method::DELETE, path),
        Some(body),
        endpoints::authorization,
    )
    .await?;
    Ok(())
}

async fn send(
    port: u16,
    (method, path): (Method, &str),
    data: Option<Value>,
    lookup: impl FnOnce(u16) -> Result<Option<HeaderValue>, endpoints::Failure> + Send + 'static,
) -> Result<(Response<hyper::body::Incoming>, Connection), Refusal> {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|_| Refusal::NODE)?;
    if !peer::runtime_owner(&stream, port == OLLAMA).await {
        return Err(Refusal::NODE);
    }
    let (mut client, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|_| Refusal::NODE)?;
    let mut guard = Connection {
        abort: Some(tokio::spawn(connection).abort_handle()),
        credential: None,
    };
    let mut req = Request::builder()
        .uri(path)
        .method(method)
        .header("host", format!("127.0.0.1:{port}"))
        .header("content-type", "application/json")
        .body(Full::new(Bytes::from(
            data.map_or_else(String::new, |v| v.to_string()),
        )))
        .map_err(|_| Refusal::BODY_INVALID)?;
    if !matches!(port, OLLAMA | STUDIO) {
        guard.credential = tokio::task::spawn_blocking(move || lookup(port))
            .await
            .map_err(|_| Refusal::NODE)?
            .map_err(|_| Refusal::NODE)?;
        if let Some(header) = &guard.credential {
            req.headers_mut()
                .insert(hyper::header::AUTHORIZATION, header.clone());
        }
    }
    let reply = client.send_request(req).await.map_err(|_| Refusal::NODE)?;
    if !reply.status().is_success() {
        return Err(Refusal::UNSUPPORTED);
    }
    Ok((reply, guard))
}

pub(super) async fn query(port: u16, path: &str, data: Option<Value>) -> Option<Value> {
    let (reply, guard) = connected(port, path, data).await.ok()?;
    let body = reply.into_body();
    let bytes = Limited::new(body, 4 << 20).collect().await.ok()?.to_bytes();
    let result: Value = serde_json::from_slice(&bytes).ok()?;
    if let Some(header) = &guard.credential {
        let key = header.to_str().ok()?.strip_prefix("Bearer ")?;
        if custom::echoes(&result, key) {
            return None;
        }
    }
    Some(result)
}

#[tokio::test]
async fn local_agent_authenticates_discovery_and_inference_without_redirects() {
    use hyper::{body::Incoming, server::conn::http1, service::service_fn};
    use std::convert::Infallible;
    let server = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let port = server.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        for (method, path) in [("GET", "/v1/models"), ("POST", "/v1/chat/completions")] {
            let (stream, _) = server.accept().await.unwrap();
            http1::Builder::new()
                .serve_connection(
                    TokioIo::new(stream),
                    service_fn(move |req: Request<Incoming>| async move {
                        assert_eq!(req.uri(), path);
                        assert_eq!(req.method(), method);
                        assert_eq!(req.headers()["authorization"], "Bearer demo-key");
                        Ok::<_, Infallible>(
                            Response::builder()
                                .status(307)
                                .header("location", "http://127.0.0.1:8080/redirect")
                                .body(Full::new(Bytes::new()))
                                .unwrap(),
                        )
                    }),
                )
                .await
                .unwrap();
        }
    });
    for (path, body) in [
        ("/v1/models", None),
        ("/v1/chat/completions", Some(serde_json::json!({}))),
    ] {
        let result = exchange(port, path, body, move |checked| {
            assert_eq!(port, checked);
            Ok(Some(HeaderValue::from_static("Bearer demo-key")))
        })
        .await;
        assert!(result.is_err());
    }
    task.await.unwrap();
    assert!(custom::echoes(
        &serde_json::json!({"data":[{"id":"name-demo-key"}]}),
        "demo-key"
    ));
}
