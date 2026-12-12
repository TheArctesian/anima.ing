//! Races and malformed private fields on the current production request paths.

use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, header},
};

use super::{
    Actor, PVE_01, PgPool, StatusCode, TimeDelta, Value, Work, apply, begin, enqueue, issue, read,
    result, selected,
};
use crate::daemon::harness::PERMITTED;

async fn waiting(pool: &PgPool, query: &str) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let blocked: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE datname = current_database()
                    AND wait_event_type = 'Lock' AND query LIKE $1)",
            )
            .bind(query)
            .fetch_one(pool)
            .await
            .unwrap();
            if blocked {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("request queued at the selected SQL statement");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h89_waited_read_cannot_return_evidence_after_grant_expiry(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    apply(&work, &daemon, "application_apply", ("always", Value::Null)).await;
    let created = issue(&work, "expires-mid-read", true).await;
    let token = created["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("scoped key")
        .to_owned();
    selected(&work, Some(&token), "RECORDED").await;
    let clock = work.daemons.clock.clone();
    let mut lock = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE jobs.application_configuration IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .unwrap();
    let request = tokio::spawn(async move { read(&work, Some(&token), PVE_01).await });
    waiting(&pool, "SELECT snapshot.revision%").await;
    clock.advance(TimeDelta::minutes(10));
    lock.commit().await.unwrap();
    let refused = request.await.unwrap();
    assert!(refused.get("errors").is_none(), "{refused}");
    assert!(refused["data"]["picked"].is_null(), "{refused}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h89_signed_duplicate_private_member_cannot_publish(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let item = begin(&work, &daemon, "application_apply", true).await;
    let terminal = result(&item, Some(("always", Value::Null))).to_string();
    let body = format!("{{\"applicationConfiguration\":null,{}", &terminal[1..]);
    let request = Request::post("/work/v1/report")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {daemon}"))
        .body(Body::from(body))
        .unwrap();
    let (status, answer) = work.daemons.send(request, PERMITTED).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(!answer.contains("applicationConfiguration"), "{answer}");
    selected(&work, None, "UNAVAILABLE").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h89_signer_retired_while_acceptance_waits_cannot_publish(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let item = begin(&work, &daemon, "application_apply", true).await;
    let terminal = result(&item, Some(("always", Value::Null)));
    let mut lock = pool.begin().await.unwrap();
    sqlx::query("SELECT device_id FROM metrics.daemons WHERE device_id::text = $1 FOR UPDATE")
        .bind(PVE_01)
        .execute(&mut *lock)
        .await
        .unwrap();
    let retirement = work.now();
    let request = async { work.report(&daemon, &terminal).await };
    let rotate = async {
        waiting(
            &pool,
            "SELECT expires_at FROM metrics.daemons%token_sha256%FOR UPDATE",
        )
        .await;
        sqlx::query("UPDATE metrics.device_keys SET state = 'retired', retired_at = $2 WHERE device_id::text = $1 AND state = 'confirmed'")
            .bind(PVE_01).bind(retirement).execute(&mut *lock).await.unwrap();
        lock.commit().await.unwrap();
    };
    let (answer, ()) = tokio::join!(request, rotate);
    assert_eq!(answer.0, StatusCode::OK, "{answer:?}");
    selected(&work, None, "UNAVAILABLE").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h89_replacement_rolls_back_or_retires_all_queued_proof(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    apply(&work, &daemon, "application_apply", ("always", Value::Null)).await;
    let created = issue(&work, "prior-enrollment", true).await;
    let key = created["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("scoped key");
    let prior = selected(&work, Some(key), "RECORDED").await;
    enqueue(&work, PVE_01, (false, Actor::for_tests()))
        .await
        .unwrap();
    let code = work.daemons.code_for(PVE_01).await;
    reject_snapshot_removal(&pool).await;
    let (status, _) = work.daemons.enrol(&code).await;
    assert_ne!(status, StatusCode::OK);
    assert_eq!(selected(&work, Some(key), "RECORDED").await, prior);
    let mut inspect = super::hosting(PVE_01, &super::json!([]));
    inspect["types"] = super::json!(["container_action"]);
    assert_eq!(
        work.claim(&daemon, &inspect).await.0,
        StatusCode::NO_CONTENT
    );

    sqlx::query("DROP TRIGGER h89_rejected_removal ON jobs.application_configuration")
        .execute(&pool)
        .await
        .unwrap();
    let replacement = work.daemons.token_for(PVE_01).await;
    assert_ne!(
        work.claim(&daemon, &inspect).await.0,
        StatusCode::NO_CONTENT
    );
    assert!(read(&work, Some(key), PVE_01).await["data"]["picked"].is_null());
    let legacy =
        super::begin_negotiated(&work, &replacement, "application_apply", (true, false)).await;
    assert_eq!(
        work.report(&replacement, &result(&legacy, None)).await.0,
        StatusCode::OK
    );
    selected(&work, None, "UNAVAILABLE").await;
}

async fn reject_snapshot_removal(pool: &PgPool) {
    sqlx::raw_sql("CREATE FUNCTION jobs.h89_reject_snapshot_removal() RETURNS trigger
                  LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'synthetic replacement rollback'; END $$;
                  CREATE TRIGGER h89_rejected_removal BEFORE DELETE ON jobs.application_configuration
                    FOR EACH ROW EXECUTE FUNCTION jobs.h89_reject_snapshot_removal();")
        .execute(pool).await.unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h89_replacement_retires_an_in_flight_offer(pool: PgPool) {
    let work = Work::new(&pool).await;
    let old = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let item = begin(&work, &old, "application_apply", true).await;
    let current = work.daemons.token_for(PVE_01).await;
    let terminal = result(&item, Some(("always", Value::Null)));
    assert_ne!(work.report(&old, &terminal).await.0, StatusCode::OK);
    // Even a valid current bearer cannot publish against the retired claim's exact stamp.
    let _ordinary = work.report(&current, &terminal).await;
    selected(&work, None, "UNAVAILABLE").await;
}
