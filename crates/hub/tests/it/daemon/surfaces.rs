//! A daemon token or an enrolment code signs in only on the daemon routes (MET-013, K8 Section 2).

#[cfg(unix)]
mod handoffs;

use std::{net::SocketAddr, sync::Arc};

use anima_hub::clock::Clock;
use async_graphql::futures_util::{SinkExt as _, StreamExt as _};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Message, client::IntoClientRequest as _, http::HeaderValue},
};

use super::harness::{Daemons, PVE_01, app};
use crate::hub::error;

/// What the hub answers to a `connection_init` with `payload` on `/graphql`.
async fn socket_answer(addr: SocketAddr, payload: Value) -> Message {
    let mut request = format!("ws://{addr}/graphql")
        .into_client_request()
        .unwrap();
    let protocol = HeaderValue::from_static("graphql-transport-ws");
    request
        .headers_mut()
        .insert("sec-websocket-protocol", protocol);
    let (mut socket, _) = connect_async(request).await.unwrap();
    let init = json!({ "type": "connection_init", "payload": payload });
    socket.send(Message::text(init.to_string())).await.unwrap();
    let answer = tokio::time::timeout(std::time::Duration::from_secs(10), socket.next()).await;
    answer.unwrap().unwrap().unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn met_013_a_daemon_token_or_code_is_refused_on_the_websocket(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let token = daemons.token_for(PVE_01).await;
    let code = daemons.code_for(PVE_01).await;
    let clock: Arc<dyn Clock> = daemons.clock.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let service = app(&pool, clock).into_make_service_with_connect_info::<SocketAddr>();
    let served = tokio::spawn(async move { axum::serve(listener, service).await.unwrap() });

    for bearer in [&token, &code] {
        let payload = json!({ "authorization": format!("Bearer {bearer}") });
        let refused = socket_answer(addr, payload).await;
        let Message::Close(Some(frame)) = refused else {
            panic!("not closed: {refused:?}");
        };
        assert_eq!(u16::from(frame.code), 4403);
    }
    let bearer = format!("Bearer {}", daemons.operator);
    let accepted = socket_answer(addr, json!({ "authorization": bearer })).await;
    assert_eq!(accepted, Message::text(r#"{"type":"connection_ack"}"#));
    served.abort();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h130_version_read_needs_a_fleet_reader_and_exposes_stale_evidence(pool: PgPool) {
    use super::{batches::cpu_batch, harness};
    let now = harness::pushing_now(&pool).await;
    let hub = Daemons::at(&pool, now).await;
    let token = hub.token_for(PVE_01).await;
    let mut batch = cpu_batch(PVE_01, now, 5.0);
    batch["daemonVersion"] = json!("1.2.3-rc.1");
    assert_eq!(
        hub.push(&token, &batch).await.0,
        axum::http::StatusCode::NO_CONTENT
    );

    let query =
        "query($id: ID!) { device(id: $id) { id metricsSource metricsStale daemonVersion } }";
    let vars = json!({"id": PVE_01});
    for bearer in [None, Some(token.as_str())] {
        let denied = hub.graphql(bearer, query, vars.clone()).await;
        assert_eq!(error(&denied).1, "UNAUTHENTICATED");
        assert!(denied["data"]["device"].is_null());
    }
    let key = harness::api_key(&hub, "READ", now).await;
    for bearer in [&key, &hub.operator] {
        let response = hub.graphql(Some(bearer), query, vars.clone()).await;
        assert_eq!(
            response["data"]["device"],
            json!({
                "id": PVE_01, "metricsSource": "DAEMON", "metricsStale": false,
                "daemonVersion": "1.2.3-rc.1"
            }),
            "{response}"
        );
    }
    hub.clock.advance(chrono::TimeDelta::seconds(31));
    let watch = anima_hub::fleet::metrics::spawn_stale_watch(
        pool.clone(),
        anima_hub::fleet::events::Bus::new(16),
        hub.clock.clone(),
    );
    for _ in 0..100 {
        if !harness::metrics_events(&pool, "warning").await.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    watch.abort();
    let late = hub.graphql(Some(&key), query, vars).await;
    assert_eq!(late["data"]["device"]["metricsStale"], true);
    assert_eq!(late["data"]["device"]["daemonVersion"], "1.2.3-rc.1");
}
