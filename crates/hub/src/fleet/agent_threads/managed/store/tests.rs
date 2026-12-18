use super::*;
#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn phone_start_replays_one_request_and_blocks_a_second_until_stopped(pool: PgPool) {
    use super::super::provider_login::tests::Workspace;
    use serde_json::json;
    let row = Workspace::seed(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE agent_threads.workspace_owners SET phone_project=$2 WHERE workspace=$1")
        .bind(row.id)
        .bind(json!({"name":"Clock","program":"codex"}))
        .execute(&mut *tx)
        .await
        .unwrap();
    let mut cmd: Command = serde_json::from_value(json!({
        "request":Uuid::now_v7(),"workspace":row.id,"generation":1,"principal":row.principal,
        "action":{"call":"start","folder":"/home/agent/workspace","program":"codex","mode":"ask","prompt":"hello"}
    })).unwrap();
    let time = (row.now, None);
    assert!(enqueue(&mut tx, row.device, &cmd, time).await.unwrap());
    assert!(!enqueue(&mut tx, row.device, &cmd, time).await.unwrap());
    let first = cmd.request;
    cmd.request = Uuid::now_v7();
    assert!(matches!(
        enqueue(&mut tx, row.device, &cmd, time).await,
        Err(Error::Refused(_))
    ));
    sqlx::query("UPDATE agent_threads.commands SET state='completed',result=$2 WHERE request=$1")
        .bind(first)
        .bind(json!({"outcome":"started","thread":first}))
        .execute(&mut *tx)
        .await
        .unwrap();
    assert!(matches!(
        enqueue(&mut tx, row.device, &cmd, time).await,
        Err(Error::Refused(_))
    ));
    let stop = Command {
        request: Uuid::now_v7(),
        action: agent_threads::control::Action::Stop { thread: first },
        ..cmd.clone()
    };
    assert!(enqueue(&mut tx, row.device, &stop, time).await.unwrap());
    sqlx::query("UPDATE agent_threads.commands SET state='completed',result=$2 WHERE request=$1")
        .bind(stop.request)
        .bind(json!({"outcome":"stopped"}))
        .execute(&mut *tx)
        .await
        .unwrap();
    assert!(enqueue(&mut tx, row.device, &cmd, time).await.unwrap());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn another_phone_observes_pending_delivery_without_receiving_the_prompt(pool: PgPool) {
    use super::super::provider_login::tests::Workspace;
    use serde_json::json;
    let row = Workspace::seed(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE agent_threads.workspace_owners SET phone_project=$2 WHERE workspace=$1")
        .bind(row.id)
        .bind(json!({"name":"Clock","program":"codex"}))
        .execute(&mut *tx)
        .await
        .unwrap();
    let first = Uuid::now_v7();
    let mut cmd: Command = serde_json::from_value(json!({
        "request":first,"workspace":row.id,"generation":1,"principal":row.principal,
        "action":{"call":"start","folder":"/home/agent/workspace","program":"codex","mode":"ask","prompt":"hello"}
    })).unwrap();
    let time = (row.now, None);
    assert!(enqueue(&mut tx, row.device, &cmd, time).await.unwrap());
    sqlx::query("UPDATE agent_threads.commands SET state='completed',result=$2 WHERE request=$1")
        .bind(first)
        .bind(json!({"outcome":"started","thread":first}))
        .execute(&mut *tx)
        .await
        .unwrap();
    cmd.request = Uuid::now_v7();
    cmd.action = serde_json::from_value(
        json!({"call":"send","thread":first,"text":"private draft","skills":[],"attachments":[]}),
    )
    .unwrap();
    assert!(enqueue(&mut tx, row.device, &cmd, time).await.unwrap());
    assert!(!enqueue(&mut tx, row.device, &cmd, time).await.unwrap());
    cmd.request = Uuid::now_v7();
    assert!(matches!(
        enqueue(&mut tx, row.device, &cmd, time).await,
        Err(Error::Refused(_))
    ));
    tx.commit().await.unwrap();
    let sessions = workspaces(&pool, row.device, row.now, Some(row.principal))
        .await
        .unwrap();
    assert_eq!(sessions[0]["session"]["pending"], true);
    assert!(!json!(sessions).to_string().contains("private draft"));
}
