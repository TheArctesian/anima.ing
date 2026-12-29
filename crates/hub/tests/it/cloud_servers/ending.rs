use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    cloud::Fault,
    yard::{Yard, text},
};
use crate::link::control::code;

const END: &str = "mutation($id: ID!, $i: CloudServerEndInput!) { \
    setCloudServerEnd(id: $id, input: $i) { deleteAt idleMinutes } }";

async fn set_end(yard: &Yard, id: &Value, end: Value) -> Value {
    let variables = json!({ "id": id, "i": end });
    yard.hub.post(Some(&yard.token), END, variables).await
}

async fn device_names(yard: &Yard) -> Vec<Value> {
    let query = "{ devices(first: 50) { edges { node { name } } } }";
    let listed = yard.hub.post(Some(&yard.token), query, json!({})).await;
    let edges = listed["data"]["devices"]["edges"].as_array().unwrap();
    (edges.iter())
        .map(|one| one["node"]["name"].clone())
        .collect()
}

/// The processor used `percent` in each of the last `minutes` minutes.
async fn used(pool: &PgPool, yard: &Yard, (minutes, percent): (i64, f64)) {
    let device = text(&yard.servers().await[0]["device"]["id"]);
    let series: uuid::Uuid = sqlx::query_scalar(
        "with made as (insert into metrics.series (id, device_id, kind, label, created_at) \
           values (gen_random_uuid(), $1::text::uuid, 'cpu_percent', '', now()) \
           on conflict do nothing returning id) \
         select id from made union all select id from metrics.series \
         where device_id = $1::text::uuid and kind = 'cpu_percent' limit 1",
    )
    .bind(&device)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "insert into metrics.minute (series_id, bucket, avg, min, max) \
         select $1, at, $3, $3, $3 from generate_series($2, $4, interval '1 minute') at \
         on conflict (series_id, bucket) do update set avg = excluded.avg",
    )
    .bind(series)
    .bind(yard.now() - TimeDelta::minutes(minutes))
    .bind(percent)
    .bind(yard.now())
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_032_a_server_goes_at_its_time_with_its_device(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.joined(json!({ "deleteAfterHours": 2 })).await;
    yard.later(119);
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 1);
    yard.later(1);
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 0);
    assert_eq!(yard.cloud.state().servers.len(), 0);
    assert!(!device_names(&yard).await.contains(&json!("web-1")));
    let revoked = |request: &Value| request["verb"] == "devices.revoke";
    assert!(yard.link.requests().iter().any(revoked));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_032_only_a_server_that_is_known_to_be_idle_goes(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.joined(json!({ "idleMinutes": 60 })).await;
    yard.later(90);
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 1, "with no readings");
    used(&pool, &yard, (30, 1.0)).await;
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 1, "with half of the readings");
    used(&pool, &yard, (60, 1.0)).await;
    used(&pool, &yard, (20, 40.0)).await;
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 1, "with 20 busy minutes");
    used(&pool, &yard, (60, 1.0)).await;
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 0, "idle");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_032_an_idle_server_with_a_session_or_an_agent_stays(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let server = yard.joined(json!({ "idleMinutes": 60 })).await;
    let device = text(&server["device"]["id"]);
    yard.later(90);
    used(&pool, &yard, (60, 1.0)).await;
    let run = async |sql: &'static str| {
        sqlx::query(sql).bind(&device).execute(&pool).await.unwrap();
    };
    run(
        "insert into sessions.sessions (id, device_id, device_name, protocol, operator_id, \
           operator_name, client_addr, started_at) \
         select gen_random_uuid(), $1::text::uuid, 'web-1', 'ssh', gen_random_uuid(), 'operator', \
           '10.10.0.77', now()",
    )
    .await;
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 1, "with a session");
    run("delete from sessions.sessions where device_id = $1::text::uuid").await;
    run(
        "insert into agent_threads.summaries (id, device_id, runner_id, program, state, title, \
           started_at, activity_at, revision) \
         select gen_random_uuid(), $1::text::uuid, gen_random_uuid(), 'codex', 'working', 'x', now(), now(), 1",
    )
    .await;
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 1, "with an agent at work");
    run("update agent_threads.summaries set state = 'idle' where device_id = $1::text::uuid").await;
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_032_a_refused_delete_is_shown_and_tried_again(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.joined(json!({ "deleteAfterHours": 1 })).await;
    yard.cloud.state().fault = Some(Fault::RefusesDelete);
    yard.later(60);
    yard.ends().await;
    let kept = yard.servers().await[0].clone();
    assert!(text(&kept["endFault"]).contains("protected"), "{kept}");
    assert!(device_names(&yard).await.contains(&json!("web-1")));
    yard.cloud.state().fault = None;
    yard.later(5);
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 1, "too early");
    yard.later(5);
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_032_a_person_changes_the_end(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let server = yard.joined(json!({ "deleteAfterHours": 1 })).await;
    let refused = set_end(&yard, &server["id"], json!({ "idleMinutes": 5 })).await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");
    let set = set_end(&yard, &server["id"], json!({})).await;
    let set = &set["data"]["setCloudServerEnd"];
    assert!(set["deleteAt"].is_null(), "{set}");
    yard.later(600);
    yard.ends().await;
    assert_eq!(yard.servers().await.len(), 1);
}
