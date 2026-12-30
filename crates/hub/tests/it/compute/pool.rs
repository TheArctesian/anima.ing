//! Signed, independent daemon identities on the production route stack.
use super::{
    Body, DOCKER_HOST, Daemons, PERMITTED, PVE_01, PgPool, Request, StatusCode, Value, claim,
    header, json, pushing_now,
};
use crate::daemon::signer::Unsigned;
use daemon_core::model_work::memory::pool::RELEASE;

async fn permission(hub: &Daemons, token: &str, signed: bool) -> StatusCode {
    let mut req = Request::post("/work/v1/model-permit")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(json!({"version":1}).to_string()))
        .unwrap();
    if !signed {
        req.extensions_mut().insert(Unsigned);
    }
    hub.send(req, PERMITTED).await.0
}

async fn exchange(hub: &Daemons, token: &str, worker: bool, signed: bool) -> (StatusCode, Value) {
    let endpoint = worker.then_some("192.168.4.2:43000");
    let body = json!({"worker": worker,"capacity": 4_000_000_000_u64, "release":RELEASE,
        "peer":uuid::Uuid::nil(),"certificate":vec![if worker{1}else{2};128],"endpoint":endpoint});
    let mut req = Request::post("/work/v1/model-pool")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .unwrap();
    if !signed {
        req.extensions_mut().insert(Unsigned);
    }
    let (status, text) = hub.send(req, PERMITTED).await;
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn rng_003_pair_signed_daemons_and_revoke_when_work_stops(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let hub = Daemons::served(&pool, now).await;
    let host = hub.token_for(DOCKER_HOST).await;
    let worker = hub.token_for(PVE_01).await;
    claim(&hub, &host, DOCKER_HOST, "on").await;
    claim(&hub, &worker, PVE_01, "on").await;
    assert_eq!(permission(&hub, &host, true).await, StatusCode::OK);
    assert_ne!(permission(&hub, &host, false).await, StatusCode::OK);
    assert_eq!(
        exchange(&hub, &worker, true, true).await.0,
        StatusCode::NO_CONTENT
    );
    assert_ne!(exchange(&hub, &host, false, false).await.0, StatusCode::OK);
    let (status, lease) = exchange(&hub, &host, false, true).await;
    assert_eq!(status, StatusCode::OK, "{lease}");
    assert_eq!(lease["peer"], PVE_01);
    assert_eq!(lease["endpoint"], "192.168.4.2:43000");
    assert_eq!(lease["certificate"][0], 1);
    assert_eq!(
        exchange(&hub, &worker, true, true).await.1["peer"],
        DOCKER_HOST
    );
    claim(&hub, &worker, PVE_01, "off").await;
    assert_eq!(
        permission(&hub, &worker, true).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        exchange(&hub, &host, false, true).await.0,
        StatusCode::NO_CONTENT
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn rng_001_local_only_on_either_party_blocks_both_renewals(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let hub = Daemons::served(&pool, now).await;
    let host = hub.token_for(DOCKER_HOST).await;
    let worker = hub.token_for(PVE_01).await;
    claim(&hub, &host, DOCKER_HOST, "on").await;
    claim(&hub, &worker, PVE_01, "on").await;
    let mut policy = super::input(false, false);
    for device in [PVE_01, DOCKER_HOST] {
        exchange(&hub, &worker, true, true).await;
        assert_eq!(exchange(&hub, &host, false, true).await.0, StatusCode::OK);
        assert_eq!(exchange(&hub, &worker, true, true).await.0, StatusCode::OK);
        policy["localOnly"] = json!(true);
        assert_eq!(
            super::set(&hub, device, policy.clone()).await["takesModelWork"],
            true
        );
        // Ask the other end first to exercise revocation of a stale peer offer.
        if device == PVE_01 {
            assert_eq!(
                exchange(&hub, &host, false, true).await.0,
                StatusCode::NO_CONTENT
            );
        } else {
            assert_eq!(
                exchange(&hub, &worker, true, true).await.0,
                StatusCode::NO_CONTENT
            );
        }
        assert_eq!(
            exchange(&hub, &host, false, true).await.0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            exchange(&hub, &worker, true, true).await.0,
            StatusCode::NO_CONTENT
        );
        policy["localOnly"] = json!(false);
        assert_eq!(
            super::set(&hub, device, policy.clone()).await["takesModelWork"],
            true
        );
    }
}

async fn standing(hub: &Daemons, token: &str) -> (StatusCode, Value) {
    let req = Request::post("/work/v1/model-permit")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(json!({"version":2}).to_string()))
        .unwrap();
    let (status, text) = hub.send(req, PERMITTED).await;
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn voc_045_the_standing_policy_leaves_out_power_activity_and_the_automatic_hold(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let hub = Daemons::served(&pool, now).await;
    let token = hub.token_for(PVE_01).await;
    let mut pushed = super::cpu_batch(PVE_01, now - chrono::TimeDelta::seconds(10), 5.0);
    pushed["hardware"] = json!({ "systemMemoryBytes": 17_179_869_184_u64, "cpuFeatures": [],
        "backends": [], "powerSource": "battery", "operatorActive": true });
    assert_eq!(hub.push(&token, &pushed).await.0, StatusCode::NO_CONTENT);
    claim(&hub, &token, PVE_01, "on").await;
    let mut wanted = super::input(true, true);
    wanted["quietHours"] = json!({"start":"22:00","end":"07:00","timeZone":"Europe/Paris"});
    super::set(&hub, PVE_01, wanted).await;
    sqlx::query("UPDATE jobs.machines SET off_until = $1 WHERE device_id = $2::uuid")
        .bind(now + chrono::TimeDelta::hours(1))
        .bind(PVE_01)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(permission(&hub, &token, true).await, StatusCode::NO_CONTENT);
    let quiet = json!({"start":"22:00","end":"07:00","zone":"Europe/Paris"});
    assert_eq!(
        standing(&hub, &token).await,
        (
            StatusCode::OK,
            json!({"version":2,"permitted":true,"memoryShare":60,"quietHours":quiet})
        )
    );
    sqlx::query("UPDATE jobs.machines SET off_by_operator = true WHERE device_id = $1::uuid")
        .bind(PVE_01)
        .execute(&pool)
        .await
        .unwrap();
    let (_, off) = standing(&hub, &token).await;
    assert_eq!(
        (&off["permitted"], &off["reason"]),
        (&json!(false), &json!("off_in_hub"))
    );
}
