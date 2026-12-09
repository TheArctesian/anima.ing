//! Daemon refusals reach the event log, rate-limited, never with the code or token (K8 3, 6; CR-15, CR-21, NET-002).

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;

use super::{
    batches::{cpu_batch, samples_of, warnings},
    harness::{
        DOCKER_HOST, Daemons, NEIGHBOUR, OUTSIDE, PERMITTED, PVE_01, metrics_events, pushing_now,
        refusal,
    },
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn cr_15_refusals_without_a_credential_are_written_once_a_minute_per_address(pool: PgPool) {
    let daemons = Daemons::new(&pool).await;
    let guess = json!({ "code": format!("anima_enrol_{}", "A".repeat(22)) }).to_string();
    let junk = "Bearer anima_daemon_nothing";
    for _ in 0..3 {
        daemons.enrol_body(guess.clone(), PERMITTED).await;
        daemons.renew_raw(Some(junk), "{}", PERMITTED).await;
    }
    daemons.enrol_body("{}", NEIGHBOUR).await;
    assert_eq!(
        metrics_events(&pool, "warning").await,
        [
            "Refused a daemon enrolment from 100.64.0.7: ENROLMENT_REFUSED.",
            "Refused a daemon enrolment from 100.64.0.8: ENROLMENT_REFUSED.",
        ]
    );

    daemons.clock.advance(TimeDelta::minutes(1));
    daemons.renew_raw(Some(junk), "{}", PERMITTED).await;
    let written = metrics_events(&pool, "warning").await;
    assert_eq!(
        written.last().unwrap(),
        "Refused a daemon token renewal from 100.64.0.7: TOKEN_REFUSED."
    );
    assert_eq!(written.len(), 3);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn cr_21_refusals_with_a_valid_token_are_written_once_a_minute_per_device(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let bearer = format!("Bearer {token}");
    // The device decides the limit, whatever the address or route; every answer stays.
    for from in [PERMITTED, NEIGHBOUR, PERMITTED] {
        let answer = daemons.renew_raw(Some(&bearer), "[]", from).await;
        assert_eq!(answer, (StatusCode::BAD_REQUEST, refusal("MALFORMED")));
        let answer = daemons.push_raw(Some(&bearer), "[]", from).await;
        assert_eq!(answer, (StatusCode::BAD_REQUEST, refusal("MALFORMED")));
    }
    let first = (
        Some("pve-01".to_owned()),
        "Refused a daemon token renewal from 100.64.0.7: MALFORMED.".to_owned(),
    );
    assert_eq!(device_warnings(&pool).await, std::slice::from_ref(&first));

    daemons.clock.advance(TimeDelta::minutes(1));
    daemons.push_raw(Some(&bearer), "[]", NEIGHBOUR).await;
    daemons.push_raw(Some(&bearer), "[]", NEIGHBOUR).await;
    let next = (
        Some("pve-01".to_owned()),
        "Refused a daemon push from 100.64.0.8: MALFORMED.".to_owned(),
    );
    assert_eq!(device_warnings(&pool).await, [first, next]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn cr_18_cr_21_a_token_of_a_device_switched_away_cannot_flood_the_event_log(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let switch =
        "mutation($id: ID!) { updateDevice(id: $id, input: { metricsSource: SSH }) { id } }";
    daemons.operate(switch, json!({ "id": PVE_01 })).await;
    for _ in 0..100 {
        let answer = daemons.push(&token, &cpu_batch(PVE_01, now, 5.0)).await;
        assert_eq!(answer, (StatusCode::UNAUTHORIZED, refusal("TOKEN_REFUSED")));
    }
    assert_eq!(device_warnings(&pool).await.len(), 1);
    daemons.clock.advance(TimeDelta::minutes(1));
    daemons.push(&token, &cpu_batch(PVE_01, now, 5.0)).await;
    assert_eq!(device_warnings(&pool).await.len(), 2);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn cr_21_one_devices_refusals_do_not_hold_back_anothers(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let pve = format!("Bearer {}", daemons.token_for(PVE_01).await);
    let docker = format!("Bearer {}", daemons.token_for(DOCKER_HOST).await);
    for _ in 0..20 {
        daemons.push_raw(Some(&pve), "[]", PERMITTED).await;
    }
    daemons.push_raw(Some(&docker), "[]", PERMITTED).await;
    daemons.renew_raw(Some(&docker), "[]", PERMITTED).await;
    let names: Vec<Option<String>> = device_warnings(&pool)
        .await
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        [Some("pve-01".to_owned()), Some("docker-host".to_owned())]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn cr_18_a_token_of_a_device_switched_away_cannot_renew(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let switch =
        "mutation($id: ID!) { updateDevice(id: $id, input: { metricsSource: SSH }) { id } }";
    daemons.operate(switch, json!({ "id": PVE_01 })).await;
    let renewed = daemons.renew(&token).await;
    assert_eq!(
        renewed,
        (StatusCode::UNAUTHORIZED, refusal("TOKEN_REFUSED"))
    );
    let next: Option<Vec<u8>> = sqlx::query_scalar(
        "SELECT next_token_sha256 FROM metrics.daemons WHERE device_id = $1::uuid",
    )
    .bind(PVE_01)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(next, None, "no renewed token was made");
    let refused = (
        Some("pve-01".to_owned()),
        "Refused a daemon token renewal from 100.64.0.7: TOKEN_REFUSED.".to_owned(),
    );
    assert_eq!(device_warnings(&pool).await, [refused]);
}

async fn device_warnings(pool: &PgPool) -> Vec<(Option<String>, String)> {
    sqlx::query_as(
        "SELECT device_name, message FROM events.event_log \
         WHERE source = 'metrics' AND severity = 'warning' AND device_id IS NOT NULL \
         ORDER BY at, id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn net_002_a_daemon_request_from_outside_the_permitted_networks_never_reaches_the_route(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::served(&pool, now).await;
    let bearer = format!("Bearer {}", daemons.token_for(PVE_01).await);
    let batch = cpu_batch(PVE_01, now, 5.0).to_string();
    let enrolment = json!({ "code": daemons.code_for(DOCKER_HOST).await }).to_string();

    let push = daemons
        .push_raw(Some(&bearer), batch.clone(), OUTSIDE)
        .await;
    assert_eq!(push.0, StatusCode::FORBIDDEN, "push");
    let renewal = daemons.renew_raw(Some(&bearer), "{}", OUTSIDE).await;
    assert_eq!(renewal.0, StatusCode::FORBIDDEN, "renew");
    let enrolled = daemons.enrol_body(enrolment.clone(), OUTSIDE).await;
    assert_eq!(enrolled.0, StatusCode::FORBIDDEN, "enrol");
    assert_eq!(samples_of(&pool, PVE_01).await, 0);
    assert!(warnings(&pool).await.is_empty(), "the routes saw nothing");
    let refusals: Vec<String> =
        sqlx::query_scalar("SELECT message FROM events.event_log WHERE source = 'access'")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(
        refusals.iter().any(|message| message.contains(OUTSIDE)),
        "{refusals:?}"
    );

    // The same requests from inside are accepted, so the refusals above were the network's.
    let push = daemons.push_raw(Some(&bearer), batch, PERMITTED).await;
    assert_eq!(push.0, StatusCode::NO_CONTENT, "push");
    let renewal = daemons.renew_raw(Some(&bearer), "{}", PERMITTED).await;
    assert_eq!(renewal.0, StatusCode::OK, "renew");
    let enrolled = daemons.enrol_body(enrolment, PERMITTED).await;
    assert_eq!(enrolled.0, StatusCode::OK, "enrol");
}
