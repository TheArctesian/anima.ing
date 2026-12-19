mod admission;
mod fixture;

use axum::{
    body::{Body, Bytes},
    http::{Request, StatusCode, header},
};
use chrono::TimeDelta;
use daemon_core::device_key::{HEADER, Subject};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::Work;
use crate::daemon::harness::{DOCKER_HOST, PERMITTED};
use fixture::RequestRow;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h75_only_the_current_signed_probe_receipt_replays(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(DOCKER_HOST).await;
    let request = RequestRow::new(&work).await;
    let probe = request.probe(&work, 1, TimeDelta::seconds(15)).await;
    let report = json!({
        "id":probe,"attempt":1,"state":"refused",
        "result":{"outcome":"refused","cause":"probe_failed","seconds":1,
                  "cleanup":{"isolation":"none","checkout":"none","secrets":"none","keychain":"none"}}
    });
    let ack = work.report(&daemon, &report).await;
    assert_eq!(ack.0, StatusCode::OK, "{ack:?}");
    assert_eq!(work.report(&daemon, &report).await, ack);
    let formatted = Request::post("/work/v1/report")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {daemon}"))
        .body(Body::from(serde_json::to_string_pretty(&report).unwrap()))
        .unwrap();
    let (status, _) = work.daemons.send(formatted, PERMITTED).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let mut changed = report.clone();
    changed["result"]["seconds"] = json!(2);
    assert_eq!(work.report(&daemon, &changed).await.0, StatusCode::CONFLICT);

    work.daemons.clock.advance(TimeDelta::seconds(10));
    request.supersede(&work).await;
    assert_eq!(work.report(&daemon, &report).await.0, StatusCode::CONFLICT);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h75_sealed_file_survives_daemon_expiry_during_signed_body(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(DOCKER_HOST).await;
    let job = fixture::apply(&work).await;
    let input = json!({"id":job,"attempt":1,"purpose":"compose_file"});
    fixture::daemon_expires(&work, TimeDelta::seconds(1)).await;

    let (status, body) = after_body_deadline(&work, &daemon, &input).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert_eq!(body, json!({"error":"TOKEN_REFUSED"}));
    let remaining: i64 =
        sqlx::query_scalar("SELECT count(*) FROM jobs.application_files WHERE job_id = $1")
            .bind(job)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(remaining, 1);
}

async fn after_body_deadline(work: &Work, daemon: &str, input: &Value) -> (StatusCode, Value) {
    let path = "/work/v1/secret";
    let body = input.to_string();
    let signer = work.daemons.signers.of(daemon).unwrap();
    let signature = signer.header(path, Subject::Body(body.as_bytes()), work.now());
    let clock = work.daemons.clock.clone();
    let slow = futures_util::stream::once(async move {
        clock.advance(TimeDelta::seconds(1));
        Ok::<_, std::convert::Infallible>(Bytes::from(body))
    });
    let request = Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {daemon}"))
        .header(HEADER, signature)
        .body(Body::from_stream(slow))
        .unwrap();
    let (status, body) = work.daemons.send(request, PERMITTED).await;
    (status, serde_json::from_str(&body).unwrap())
}
