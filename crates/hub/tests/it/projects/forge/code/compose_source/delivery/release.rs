//! H178 model at the release point: one pin changes after the queue and before the files.
//! The model and its assumptions are in the parent module.

use anima_hub::clock::Clock as _;

use super::{
    COMPOSE, ENVIRONMENT, Fixture, PgPool, StatusCode, TimeDelta, Uuid, Value, json, sha, stage,
};

/// The one pin that changes between the queue and the release.
enum Change {
    Stamp,
    Owner,
    Requester,
    Installation,
    SourceStamp,
    Enrollment,
    Expiry,
}

/// Queues and claims a confirmed handoff, applies `change`, and returns the daemon token.
async fn changed(fixture: &Fixture, change: Change) -> (Uuid, Value, String) {
    stage(&fixture.forge, &sha(7), COMPOSE);
    let application = fixture.receipt(fixture.forge.clock.now()).await;
    let queued = fixture.queue(application, ENVIRONMENT).await;
    assert_eq!(fixture.refusal().await, None, "{queued}");
    let item = fixture.preparing().await;
    let daemon = apply(fixture, change, application, &item).await;
    (
        application,
        item,
        daemon.unwrap_or_else(|| fixture.token.clone()),
    )
}

/// Makes the change; returns the token of the new enrollment when the change replaced it.
async fn apply(
    fixture: &Fixture,
    change: Change,
    application: Uuid,
    item: &Value,
) -> Option<String> {
    let job: Uuid = item["id"].as_str().unwrap().parse().unwrap();
    let (statement, id) = match change {
        // An older writer or a restore lost the handoff stamp of a marked job.
        Change::Stamp => (
            "DELETE FROM h178.receipts WHERE application_id = $1",
            Some(application),
        ),
        // A different account now holds the Hub: a reset or a restore gave a new account ID.
        Change::Owner => (
            "WITH gone AS (DELETE FROM access.operators RETURNING username)
             INSERT INTO access.operators (id, username, password_hash, created_at)
             SELECT gen_random_uuid(), username, 'replaced', now() FROM gone",
            None,
        ),
        // Another writer replaced the installation that the job was stamped with.
        Change::Installation => (
            "UPDATE jobs.application_machines SET history_generation = gen_random_uuid()
             WHERE application_id = $1",
            Some(application),
        ),
        // An older writer or a restore lost the immutable source stamp of the job.
        Change::SourceStamp => (
            "DELETE FROM jobs.application_repository_work WHERE job_id = $1",
            Some(job),
        ),
        Change::Requester => {
            let revoke = "mutation($id: ID!) { revokeApiKey(id: $id) }";
            let revoked = fixture
                .forge
                .kit
                .post(revoke, json!({"id": fixture.requester}))
                .await;
            assert!(revoked["data"]["revokeApiKey"].is_string(), "{revoked}");
            return None;
        }
        Change::Enrollment => return Some(fixture.replace_enrollment().await),
        Change::Expiry => {
            for _ in 0..4 {
                fixture.daemons.clock.advance(TimeDelta::seconds(76));
                fixture.report_preparing(item).await;
            }
            return None;
        }
    };
    let query = sqlx::query(statement);
    let query = match id {
        Some(id) => query.bind(id),
        None => query,
    };
    assert_eq!(
        query.execute(fixture.pool()).await.unwrap().rows_affected(),
        1
    );
    None
}

/// Neither file leaves the Hub, and the delivery queues nothing else.
async fn refused_after(pool: &PgPool, change: Change, reason: &str) {
    let fixture = Fixture::new(pool).await;
    let (application, item, daemon) = changed(&fixture, change).await;
    for purpose in ["compose_file", "environment_file"] {
        let (status, body) = fixture.release(&daemon, &item, purpose).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body, json!({"error":"SECRET_REFUSED"}));
        assert_eq!(fixture.refusal().await.as_deref(), Some(reason));
    }
    let [jobs, sealed, _, released, _] = fixture.custody(application).await;
    assert_eq!([jobs, sealed, released], [1, 2, 0]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_release_refuses_a_marked_job_whose_stamp_is_lost(pool: PgPool) {
    refused_after(&pool, Change::Stamp, "handoff_unproven").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_release_refuses_a_replaced_owner(pool: PgPool) {
    refused_after(&pool, Change::Owner, "owner_changed").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_release_refuses_a_withdrawn_requester(pool: PgPool) {
    refused_after(&pool, Change::Requester, "requester_withdrawn").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_release_refuses_a_replaced_installation(pool: PgPool) {
    refused_after(&pool, Change::Installation, "service_changed").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_release_refuses_a_lost_source_stamp(pool: PgPool) {
    refused_after(&pool, Change::SourceStamp, "source_unproven").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_release_refuses_a_replaced_enrollment(pool: PgPool) {
    refused_after(&pool, Change::Enrollment, "machine_changed").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_release_refuses_after_the_five_minute_receipt(pool: PgPool) {
    refused_after(&pool, Change::Expiry, "expired").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_negative_control_an_ordinary_apply_reaches_a_replaced_enrollment(pool: PgPool) {
    // With no receipt there is no mark, and the candidate check stays out. The existing release
    // path binds the device, holder and attempt, not the enrollment that claimed the attempt.
    let fixture = Fixture::new(&pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let queued = fixture.queue(Uuid::now_v7(), ENVIRONMENT).await;
    assert!(queued["errors"].is_null(), "{queued}");
    let item = fixture.preparing().await;
    let daemon = fixture.replace_enrollment().await;
    for (purpose, value) in [("compose_file", COMPOSE), ("environment_file", ENVIRONMENT)] {
        let (status, body) = fixture.release(&daemon, &item, purpose).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["value"], value);
    }
    assert_eq!(fixture.refusal().await, None);
}
