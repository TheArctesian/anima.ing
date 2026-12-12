//! A late ordinary Done cannot publish H87 evidence after a stop or expiry.

use std::time::Duration;

use super::{
    COMPOSE, ENVIRONMENT, Fixture, PVE_01, PgPool, QUEUE, StatusCode, TimeDelta, application, done,
    json, queue, sha, stage,
};
use anima_hub::clock::Clock as _;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h87_done_after_a_stop_keeps_ordinary_receipt_without_applied_proof(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let app = application(&queue(&fixture.forge, "main", "PINNED").await);
    let item = fixture.start("application_apply").await;
    let stopped = fixture
        .forge
        .kit
        .post(
            "mutation($id: ID!) { stopJob(id: $id) }",
            json!({"id":item["id"]}),
        )
        .await;
    assert_eq!(stopped["data"]["stopJob"], true, "{stopped}");
    fixture.done(&item).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h87_expiry_while_writing_evidence_keeps_ordinary_done_without_applied_proof(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let app = application(&queue(&fixture.forge, "main", "PINNED").await);
    let item = fixture.start("application_apply").await;
    sqlx::query("UPDATE metrics.daemons SET expires_at = $2 WHERE device_id = $1::uuid")
        .bind(PVE_01)
        .bind(fixture.daemons.clock.now() + TimeDelta::seconds(5))
        .execute(&pool)
        .await
        .unwrap();
    let mut waiting = pool.begin().await.unwrap();
    sqlx::query("SELECT application_id FROM jobs.application_repository_source FOR UPDATE")
        .execute(&mut *waiting)
        .await
        .unwrap();
    let terminal = fixture.post("report", done(&item));
    let (report, ()) = tokio::join!(terminal, async {
        await_write(&pool).await;
        fixture.daemons.clock.advance(TimeDelta::seconds(5));
        waiting.commit().await.unwrap();
    });
    assert_eq!(report.0, StatusCode::OK, "{report:?}");
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
}

async fn await_write(pool: &PgPool) {
    tokio::time::timeout(Duration::from_secs(8), async {
        loop {
            let blocked: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                    WHERE datname = current_database() AND wait_event_type = 'Lock'
                      AND query LIKE 'UPDATE jobs.application_repository_source AS source SET settled_at%')")
                .fetch_one(pool).await.unwrap();
            if blocked { return; }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }).await.expect("the signed report waited at the provenance write");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h87_direct_apply_and_ambiguous_signed_report_never_inherit_a_source(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let forge = &fixture.forge;
    stage(forge, &sha(7), COMPOSE);
    let app = application(&queue(forge, "main", "PINNED").await);
    let item = fixture.start("application_apply").await;
    fixture.done(&item).await;
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(7));

    let direct = forge.kit.post(
        "mutation($input: ApplicationApplyInput!) { queueApplicationApply(input: $input) { id } }",
        json!({"input": {"applicationId": app, "deviceId": PVE_01, "composeFile": COMPOSE, "environmentFile": ENVIRONMENT}}),
    ).await;
    assert!(
        direct["data"]["queueApplicationApply"]["id"].is_string(),
        "{direct}"
    );
    let direct = fixture.start("application_apply").await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
    fixture.done(&direct).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());

    stage(forge, &sha(8), COMPOSE);
    let queued = forge
        .kit
        .post(
            QUEUE,
            json!({"input": {"applicationId":app, "deviceId":PVE_01,
        "repository":forge.repository,"path":"deploy/compose.yaml","ref":sha(8),"follow":"PINNED",
        "environmentFile": ENVIRONMENT}}),
        )
        .await;
    assert_eq!(application(&queued), app);
    let item = fixture.start("application_apply").await;
    let terminal = done(&item);
    let raw = terminal.to_string().replacen('{', "{\"attempt\":0,", 1);
    let ordinary = fixture.post_bytes("report", raw).await;
    assert_eq!(ordinary.0, StatusCode::OK, "{ordinary:?}");
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
    let replay = fixture.post("report", terminal).await;
    assert_eq!(replay.0, StatusCode::OK, "{replay:?}");
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
}
