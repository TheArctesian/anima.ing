use super::{full_node, store};
use chrono::TimeDelta;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn idle_phone_setup_retains_history_and_rechecks_capacity(pool: PgPool) {
    let (device, mut cmd, now) = full_node(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    let label = json!({"name":"Sketch","program":"codex"});
    let past = now - TimeDelta::hours(26);
    assert!(store::enqueue(&mut tx, device, &cmd, past).await.unwrap());
    store::bind_project(&mut tx, (device, &cmd), &label, true)
        .await
        .unwrap();
    sqlx::query("UPDATE agent_threads.workspace_requests SET state='expired' WHERE request=$1")
        .bind(cmd.request)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let recent = store::inventory(&pool, device, cmd.principal, now - TimeDelta::hours(2))
        .await
        .unwrap();
    assert_eq!(recent["archived"], json!([]));
    let view = store::inventory(&pool, device, cmd.principal, now)
        .await
        .unwrap();
    assert_eq!(
        view["archived"],
        json!([{"workspace":cmd.workspace,"request":cmd.request}])
    );
    assert_eq!(view["workspaces"].as_array().unwrap().len(), 127);
    let mut tx = pool.begin().await.unwrap();
    assert!(!store::enqueue(&mut tx, device, &cmd, now).await.unwrap());
    cmd.request = Uuid::now_v7();
    let mut another = cmd.clone();
    another.workspace = Uuid::now_v7();
    another.request = Uuid::now_v7();
    assert!(
        store::enqueue(&mut tx, device, &another, now)
            .await
            .unwrap()
    );
    assert!(store::enqueue(&mut tx, device, &cmd, now).await.is_err());
    tx.rollback().await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(store::enqueue(&mut tx, device, &cmd, now).await.unwrap());
    store::bind_project(&mut tx, (device, &cmd), &label, true)
        .await
        .unwrap();
    sqlx::query("UPDATE agent_threads.workspace_requests SET state='unresolved' WHERE request=$1")
        .bind(cmd.request)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let later = store::inventory(&pool, device, cmd.principal, now + TimeDelta::days(3))
        .await
        .unwrap();
    assert_eq!(later["archived"], json!([]));
}
