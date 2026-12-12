//! Explicit W7 replacement retires the threshold generation without waiting for new traffic.

use std::time::Duration;

use anima_hub::fleet::{events::Bus, metrics::spawn_stale_watch};
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{DurationRound as _, TimeDelta};
use daemon_core::device_key::Proof;
use serde_json::json;
use sqlx::PgPool;

use super::{Daemons, PVE_01, configured, push, pushing_now, sealed, slots};
use crate::daemon::{
    harness::PERMITTED,
    signer::{self, Signer},
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_manual_key_replacement_and_idle_watch_retire_evidence(pool: PgPool) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let generation = configured(&pool, start).await;
    daemons.clock.advance(TimeDelta::seconds(10));
    push(&daemons, &token, start + TimeDelta::seconds(10), 0.0).await;

    let renewed = daemons.renewed(&token).await;
    daemons.clock.advance(TimeDelta::seconds(10));
    push(&daemons, &renewed, start + TimeDelta::seconds(20), 50.0).await;
    assert_eq!(slots(&pool, generation).await, 2);
    replace_key(&daemons, &renewed).await;

    daemons.clock.advance(TimeDelta::seconds(10));
    push(&daemons, &renewed, start + TimeDelta::seconds(30), 50.0).await;
    assert_eq!(slots(&pool, generation).await, 2);
    assert!(
        sealed(&pool, generation, start + TimeDelta::seconds(200))
            .await
            .is_none()
    );

    daemons.clock.advance(TimeDelta::minutes(8));
    let watch = spawn_stale_watch(pool.clone(), Bus::new(16), daemons.clock.clone());
    let pruned = tokio::time::timeout(Duration::from_secs(3), async {
        while slots(&pool, generation).await != 0 {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await;
    watch.abort();
    pruned.expect("the idle watch prunes evidence with no later push or read");
}

async fn replace_key(daemons: &Daemons, token: &str) {
    let old = daemons.signers.of(token).unwrap();
    let (key, offer) = signer::offer(&Proof::Add {
        device: old.device,
        hub: old.hub,
    });
    let request = Request::post("/daemon/v1/device-key")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(
            json!({ "device": old.device, "key": offer }).to_string(),
        ))
        .unwrap();
    let (status, answer) = daemons.send(request, PERMITTED).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&answer).unwrap()["state"],
        "waiting"
    );

    let id = key.public().id().to_string();
    let answer = daemons
        .operate(
            "mutation($id: ID!, $key: String!) {
            confirmDeviceKey(deviceId: $id, keyId: $key) { deviceKeys { keyId state } }
        }",
            json!({ "id": PVE_01, "key": id }),
        )
        .await;
    assert_eq!(
        answer["data"]["confirmDeviceKey"]["deviceKeys"],
        json!([{ "keyId": id, "state": "CONFIRMED" }])
    );
    daemons.signers.keep(token, Signer { key, ..old });
}
