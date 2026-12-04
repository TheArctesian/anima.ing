use super::{Browser, COOKIE};
use crate::fleet::targets::AddressPolicy;
use agent_threads::managed::preview::{
    Binding, FORWARD_PATH, FORWARD_PROTOCOL, ForwardSession, Open,
};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{StatusCode, header},
    middleware::from_fn_with_state,
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use futures_util::{SinkExt as _, StreamExt as _};
use sha2::{Digest as _, Sha256};
use sqlx::PgPool;
use std::{sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    net::{TcpListener, UnixListener, UnixStream},
};
use tokio_tungstenite::tungstenite::{Message, client::IntoClientRequest as _};
use tower::ServiceExt as _;
use uuid::Uuid;

const APP_ORIGIN: &str = "https://hub.example.test";
const DEVICE_ADDRESS: &str = "fd41:4e49:4d41::7";

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../../tests/fixtures", scripts("devices"))
)]
async fn preview_http_handoffs_reach_only_the_leased_workspace_and_close_on_revocation(
    pool: PgPool,
) {
    let binding = seed_preview(&pool).await;
    let folder = tempfile::tempdir().unwrap();
    let dial = folder.path().join("dial");
    let listener = UnixListener::bind(&dial).unwrap();
    let fixture = tokio::spawn(workspace_peer(listener, binding.clone()));
    let app = preview_router(&pool, dial, binding.endpoint);
    let (forward, cookie) = browser_then_forward(&app, &pool, &binding).await;
    let live = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let port = live.local_addr().unwrap().port();
    let router = app.router.clone();
    let server = tokio::spawn(async move { axum::serve(live, router).await.unwrap() });
    exercise_forward(port, &app.host, &forward, revoke(&pool, binding.endpoint)).await;
    assert_eq!(
        browse(&app, &cookie).await.status(),
        StatusCode::UNAUTHORIZED,
        "a browser tab's existing cookie cannot read another response after revocation"
    );
    server.abort();
    tokio::time::timeout(Duration::from_secs(5), fixture)
        .await
        .unwrap()
        .unwrap();
}

async fn seed_preview(pool: &PgPool) -> Binding {
    let device: Uuid = "0190a000-0000-7000-8002-000000000002".parse().unwrap();
    let now = chrono::Utc::now();
    let expiry = now + chrono::TimeDelta::minutes(2);
    let binding = Binding {
        endpoint: Uuid::now_v7(),
        principal: Uuid::now_v7(),
        grant: Uuid::now_v7(),
        workspace: Uuid::now_v7(),
        generation: 7,
        port: 3000,
        expires_at: u64::try_from(expiry.timestamp()).unwrap(),
    };
    sqlx::query("UPDATE devices.devices SET host=$2 WHERE id=$1")
        .bind(device)
        .bind(DEVICE_ADDRESS)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO agent_threads.workspaces (device_id,workspace,generation,ready,enabled,seen_at) VALUES ($1,$2,7,true,true,$3)")
        .bind(device).bind(binding.workspace).bind(now).execute(pool).await.unwrap();
    sqlx::query(
        "INSERT INTO agent_threads.previews
        (endpoint,grant_id,device_id,workspace,generation,principal,port,created_at,expires_at)
        VALUES ($1,$2,$3,$4,7,$5,3000,$6,$7)",
    )
    .bind(binding.endpoint)
    .bind(binding.grant)
    .bind(device)
    .bind(binding.workspace)
    .bind(binding.principal)
    .bind(now)
    .bind(expiry)
    .execute(pool)
    .await
    .unwrap();
    binding
}

async fn seed_handoff(pool: &PgPool, binding: &Binding, nonce: u8) -> String {
    let ticket = URL_SAFE_NO_PAD.encode([nonce; 32]);
    sqlx::query("INSERT INTO agent_threads.preview_sessions (handoff_hash,endpoint,principal,handoff_expires,expires_at)
        VALUES ($1,$2,$3,now()+interval '30 seconds',to_timestamp($4))")
        .bind(Sha256::digest(ticket.as_bytes()).to_vec()).bind(binding.endpoint)
        .bind(binding.principal).bind(i64::try_from(binding.expires_at).unwrap())
        .execute(pool).await.unwrap();
    ticket
}

async fn revoke(pool: &PgPool, endpoint: Uuid) {
    sqlx::query("UPDATE agent_threads.previews SET revoked=true WHERE endpoint=$1")
        .bind(endpoint)
        .execute(pool)
        .await
        .unwrap();
}

struct App {
    router: Router,
    host: String,
}

fn preview_router(pool: &PgPool, dial: std::path::PathBuf, endpoint: uuid::Uuid) -> App {
    let config = crate::config::from_env(&std::collections::BTreeMap::from([
        ("ANIMA_PUBLIC_ORIGIN".to_owned(), APP_ORIGIN.to_owned()),
        (
            "ANIMA_PREVIEW_ORIGIN".to_owned(),
            "https://previews.example.test".to_owned(),
        ),
    ]))
    .unwrap();
    let origins = config.preview_origins.unwrap();
    let host = origins
        .origin(endpoint)
        .strip_prefix("https://")
        .unwrap()
        .to_owned();
    let router = Router::new()
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(from_fn_with_state(
            Browser {
                pool: pool.clone(),
                clock: Arc::new(crate::clock::SystemClock),
                origins,
                app_origin: APP_ORIGIN.to_owned(),
                policy: AddressPolicy::default().reaching_link(Some(dial)),
                slots: Arc::new(tokio::sync::Semaphore::new(4)),
            },
            super::route,
        ));
    App { router, host }
}

async fn browser_then_forward(
    app: &App,
    pool: &PgPool,
    binding: &Binding,
) -> (ForwardSession, String) {
    let ticket = seed_handoff(pool, binding, 1).await;
    let cookie = check_browser(app, &ticket).await;
    assert_eq!(
        redeem_forward(app, ticket).await.status(),
        StatusCode::UNAUTHORIZED
    );
    let ticket = seed_handoff(pool, binding, 2).await;
    let response = redeem_forward(app, ticket.clone()).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        redeem_forward(app, ticket).await.status(),
        StatusCode::UNAUTHORIZED
    );
    let bytes = to_bytes(response.into_body(), 512).await.unwrap();
    (serde_json::from_slice(&bytes).unwrap(), cookie)
}

async fn check_browser(app: &App, ticket: &str) -> String {
    let handoff = axum::http::Request::post("/.anima/handoff")
        .header(header::HOST, &app.host)
        .header(header::ORIGIN, APP_ORIGIN)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(format!("token={ticket}")))
        .unwrap();
    let response = app.router.clone().oneshot(handoff).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    for attribute in ["Path=/", "Secure", "HttpOnly", "SameSite=Strict"] {
        assert!(set_cookie.split(';').any(|part| part.trim() == attribute));
    }
    let cookie = set_cookie.split(';').next().unwrap().to_owned();
    assert!(cookie.starts_with(COOKIE));
    let response = browse(app, &cookie).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(response.into_body(), 256).await.unwrap(),
        "workspace response"
    );
    cookie
}

async fn browse(app: &App, cookie: &str) -> axum::response::Response {
    let request = axum::http::Request::get("/public")
        .header(header::HOST, &app.host)
        .header(header::COOKIE, format!("{cookie}; app_session=fixture"))
        .body(Body::empty())
        .unwrap();
    app.router.clone().oneshot(request).await.unwrap()
}

async fn redeem_forward(app: &App, ticket: String) -> axum::response::Response {
    let request = axum::http::Request::post(FORWARD_PATH)
        .header(header::HOST, &app.host)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(Body::from(ticket))
        .unwrap();
    app.router.clone().oneshot(request).await.unwrap()
}

async fn workspace_peer(listener: UnixListener, expected: Binding) {
    let mut browser = accept_open(&listener, &expected).await;
    serve_browser(&mut browser).await;
    let mut forward = accept_open(&listener, &expected).await;
    let mut request = [0; 15];
    forward.read_exact(&mut request).await.unwrap();
    assert_eq!(&request, b"workspace input");
    forward.write_all(b"workspace bytes").await.unwrap();
    assert_eq!(forward.read(&mut [0_u8; 1]).await.unwrap(), 0);
}

async fn serve_browser(browser: &mut BufReader<UnixStream>) {
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        assert!(browser.read_line(&mut line).await.unwrap() > 0);
        if line == "\r\n" {
            break;
        }
        lines.push(line.trim_end().to_owned());
    }
    assert_eq!(lines[0], "GET /public HTTP/1.1");
    assert!(
        lines
            .iter()
            .any(|line| line.eq_ignore_ascii_case("host: localhost:3000"))
    );
    assert!(lines.contains(&"cookie: app_session=fixture".to_owned()));
    assert!(lines.iter().all(|line| !line.contains(COOKIE)));
    browser
        .write_all(
            b"HTTP/1.1 200 OK\r\nContent-Length: 18\r\nConnection: close\r\n\r\nworkspace response",
        )
        .await
        .unwrap();
    browser.shutdown().await.unwrap();
}

async fn accept_open(listener: &UnixListener, expected: &Binding) -> BufReader<UnixStream> {
    let (stream, _) = listener.accept().await.unwrap();
    let mut stream = BufReader::new(stream);
    let mut line = String::new();
    stream.read_line(&mut line).await.unwrap();
    let prefix = format!("preview {DEVICE_ADDRESS} ");
    let raw = URL_SAFE_NO_PAD
        .decode(line.trim_end().strip_prefix(&prefix).unwrap())
        .unwrap();
    let open: Open = serde_json::from_slice(&raw).unwrap();
    assert_eq!(&open.binding, expected);
    stream.write_all(b"ok\n").await.unwrap();
    stream
}

async fn exercise_forward(
    port: u16,
    host: &str,
    session: &ForwardSession,
    revoke: impl Future<Output = ()>,
) {
    let mut request = format!("ws://127.0.0.1:{port}{FORWARD_PATH}")
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert(header::HOST, host.parse().unwrap());
    request.headers_mut().insert(
        header::AUTHORIZATION,
        format!("Bearer {}", session.token).parse().unwrap(),
    );
    request.headers_mut().insert(
        header::SEC_WEBSOCKET_PROTOCOL,
        FORWARD_PROTOCOL.parse().unwrap(),
    );
    let (mut stream, response) = tokio::time::timeout(
        Duration::from_secs(5),
        tokio_tungstenite::connect_async(request),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(
        response.headers()[header::SEC_WEBSOCKET_PROTOCOL],
        FORWARD_PROTOCOL
    );
    stream
        .send(Message::Binary(b"workspace input".as_slice().into()))
        .await
        .unwrap();
    let reply = tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .unwrap();
    assert_eq!(
        reply.unwrap().unwrap(),
        Message::Binary(b"workspace bytes".as_slice().into())
    );
    revoke.await;
    let closed = tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .unwrap();
    assert!(matches!(
        closed,
        None | Some(Ok(Message::Close(_)) | Err(_))
    ));
}
