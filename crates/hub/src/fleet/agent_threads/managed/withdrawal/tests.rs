use super::*;
use crate::fleet::agent_threads::managed::{provider_login::tests::Workspace, store::enqueue};
use agent_threads::{control::Action, managed::Command};
use serde_json::{Value, json};
use uuid::Uuid;

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn withdrawn_shared_provider_stops_only_the_bound_session_once(pool: sqlx::PgPool) {
    let row = Workspace::seed(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    let mut start: Command = serde_json::from_value(json!({
        "request":Uuid::now_v7(),"workspace":row.id,"generation":1,"principal":row.principal,
        "action":{"call":"start","folder":"/home/agent/workspace","program":"codex","mode":"ask","prompt":"hello"}
    })).unwrap();
    let time = (row.now, None);
    assert!(enqueue(&mut tx, row.device, &start, time).await.unwrap());
    grant(&mut tx, &row).await;
    start.request = Uuid::now_v7();
    assert!(enqueue(&mut tx, row.device, &start, time).await.unwrap());
    sqlx::query("UPDATE agent_threads.commands SET state='completed',result=jsonb_build_object('outcome','started','thread',request)")
        .execute(&mut *tx).await.unwrap();
    queue_stops(&mut tx, row.device, row.now).await.unwrap();
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM agent_threads.commands")
            .fetch_one(&mut *tx)
            .await
            .unwrap(),
        2
    );
    sqlx::query("UPDATE agent_threads.provider_grants SET revoked=true")
        .execute(&mut *tx)
        .await
        .unwrap();
    for _ in 0..2 {
        queue_stops(&mut tx, row.device, row.now).await.unwrap();
    }
    let stops: Vec<Value> =
        sqlx::query_scalar("SELECT payload FROM agent_threads.commands WHERE state='queued'")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
    assert_eq!(stops.len(), 1);
    let stop: Command = serde_json::from_value(stops[0].clone()).unwrap();
    assert!(stop.fits());
    assert_eq!(
        (stop.workspace, stop.generation, stop.principal),
        (row.id, 1, row.principal)
    );
    assert!(matches!(stop.action, Action::Stop { thread } if thread == start.request));
}

async fn grant(tx: &mut PgConnection, row: &Workspace) {
    let source: DeviceId = "0190a000-0000-7000-8002-000000000008".parse().unwrap();
    for (device, byte) in [(row.device, 1_u8), (source, 2)] {
        sqlx::query("INSERT INTO metrics.daemons(device_id,token_sha256,expires_at) VALUES($1,$2,now()+interval '1 day')")
            .bind(device).bind(vec![byte;32]).execute(&mut *tx).await.unwrap();
    }
    sqlx::query("INSERT INTO bots.sign_in_reports VALUES ($1,1,now())")
        .bind(source)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("INSERT INTO bots.sign_in_sources VALUES ($1,'codex','signed_in','permitted')")
        .bind(source)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("INSERT INTO agent_threads.provider_grants
        (device_id,workspace,generation,principal,program,source,source_enrollment,target_enrollment,session,expires_at,confirmed)
        SELECT d.device_id,$2,1,$3,'codex',f.device_id,f.threshold_enrollment_generation,
        d.threshold_enrollment_generation,gen_random_uuid(),now()+interval '1 hour',true
        FROM metrics.daemons d JOIN metrics.daemons f ON f.device_id=$4 WHERE d.device_id=$1")
        .bind(row.device).bind(row.id).bind(row.principal).bind(source).execute(tx).await.unwrap();
}
