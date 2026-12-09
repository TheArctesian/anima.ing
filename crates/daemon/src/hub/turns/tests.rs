use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use axum::{Router, extract::State, http::StatusCode, routing::post};
use daemon_core::wire::DaemonToken;
use tokio::sync::Notify;

use crate::hub::{
    Call, HubClient,
    answer::{Answer, Cause},
};

#[derive(Clone, Default)]
struct Hub {
    occupied: Arc<AtomicBool>,
    arrived: Arc<Notify>,
    release: Arc<Notify>,
}

async fn ordinary(State(hub): State<Hub>) -> StatusCode {
    if hub.occupied.swap(true, Ordering::SeqCst) {
        return StatusCode::SERVICE_UNAVAILABLE;
    }
    hub.arrived.notify_one();
    hub.release.notified().await;
    hub.occupied.store(false, Ordering::SeqCst);
    StatusCode::NO_CONTENT
}

async fn call(client: &HubClient, token: &DaemonToken, route: &'static str) -> Answer<()> {
    client
        .post(
            Call {
                route,
                bearer: Some(token),
                body: zeroize::Zeroizing::new(b"{}".to_vec()),
                ok: &[204],
                response_limit: 1024,
            },
            |_, _| Some(()),
        )
        .await
}

#[tokio::test]
async fn ordinary_calls_share_a_turn_across_clients_without_blocking_command_polls() {
    let hub = Hub::default();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url: reqwest::Url = format!("http://{}/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let app = Router::new()
        .route("/ordinary", post(ordinary))
        .route(
            "/work/v1/commands",
            post(|| async { StatusCode::NO_CONTENT }),
        )
        .route(
            "/daemon/v1/sessions/reads",
            post(|| async { StatusCode::NO_CONTENT }),
        )
        .with_state(hub.clone());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = HubClient::new(url.clone(), std::time::Duration::from_secs(5)).unwrap();
    let other = HubClient::new(url.clone(), std::time::Duration::from_secs(5)).unwrap();
    let short = HubClient::new(url, std::time::Duration::from_millis(100)).unwrap();
    let token = DaemonToken::from_random([31; 32]);
    let first = call(&client, &token, "ordinary");
    tokio::pin!(first);
    tokio::select! {
        () = hub.arrived.notified() => {},
        answer = &mut first => panic!("the first request must remain in flight: {answer:?}"),
    }
    assert_eq!(
        call(&short, &token, "ordinary").await,
        Answer::Failed(Cause::Timeout)
    );
    assert_eq!(
        call(&other, &token, "work/v1/commands").await,
        Answer::Accepted(())
    );
    // The long request for the reads of sessions (K8 Section 13.2, TH202) takes no turn either.
    assert_eq!(
        call(&other, &token, crate::hub::sessions::READS).await,
        Answer::Accepted(())
    );
    hub.release.notify_one();
    assert_eq!(first.await, Answer::Accepted(()));
    hub.release.notify_one();
    assert_eq!(call(&other, &token, "ordinary").await, Answer::Accepted(()));
    server.abort();
}
