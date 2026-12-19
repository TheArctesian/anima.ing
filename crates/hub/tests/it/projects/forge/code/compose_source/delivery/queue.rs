//! H178 model at the queue point: one pin changes after the receipt and before the queue.
//! The model and its assumptions are in the parent module.

use anima_hub::clock::Clock as _;

use super::{
    COMPOSE, DOCKER_HOST, ENVIRONMENT, Fixture, PgPool, StatusCode, Value, file, json, sha, stage,
};

fn queued_id(queued: &Value) -> &str {
    queued["data"]["queueApplicationApplyFromRepository"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("not queued: {queued}"))
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_unchanged_receipt_queues_once_and_releases_each_file_once(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let application = fixture.receipt(fixture.forge.clock.now()).await;
    let queued = fixture.queue(application, ENVIRONMENT).await;
    assert_eq!(fixture.refusal().await, None, "{queued}");
    let id = queued_id(&queued).to_owned();
    // A later branch move changes no sealed byte. The release reads no provider.
    stage(&fixture.forge, &sha(8), &COMPOSE.replace("web:1", "web:2"));
    let item = fixture.preparing().await;
    assert_eq!(item["id"], id);
    for (purpose, value) in [("compose_file", COMPOSE), ("environment_file", ENVIRONMENT)] {
        let (status, body) = fixture.release(&fixture.token, &item, purpose).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["value"], value);
        let again = fixture.release(&fixture.token, &item, purpose).await;
        assert_eq!(again.0, StatusCode::CONFLICT);
    }
    assert_eq!(fixture.refusal().await, None);
    let [jobs, sealed, bound, released, _] = fixture.custody(application).await;
    assert_eq!([jobs, sealed, bound, released], [1, 0, 1, 2]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_queue_refuses_a_moved_branch_a_substituted_file_and_a_changed_environment(
    pool: PgPool,
) {
    let fixture = Fixture::new(&pool).await;
    let substituted = COMPOSE.replace("web:1", "web:2");
    let sibling = file("sibling/compose.yaml", COMPOSE.as_bytes());
    let cases = [
        (sha(8), COMPOSE, None, ENVIRONMENT, "source_moved"),
        (
            sha(7),
            substituted.as_str(),
            None,
            ENVIRONMENT,
            "source_substituted",
        ),
        (
            sha(7),
            COMPOSE,
            Some(&sibling),
            ENVIRONMENT,
            "source_unproven",
        ),
        (
            sha(7),
            COMPOSE,
            None,
            "VALUE=changed\n",
            "environment_changed",
        ),
    ];
    for (head, text, served, environment, reason) in cases {
        let application = fixture.receipt(fixture.forge.clock.now()).await;
        stage(&fixture.forge, &head, text);
        if let Some(served) = served {
            fixture.forge.ok("/contents/deploy/compose.yaml", served);
        }
        let queued = fixture.queue(application, environment).await;
        assert_eq!(fixture.refusal().await.as_deref(), Some(reason), "{queued}");
        fixture
            .nothing_queued(application, &queued, &fixture.token)
            .await;
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_queue_refuses_expiry_a_replaced_enrollment_and_a_withdrawn_requester(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let expired = fixture.receipt(fixture.forge.clock.now()).await;
    fixture.forge.clock.advance(301);
    let queued = fixture.queue(expired, ENVIRONMENT).await;
    assert_eq!(fixture.refusal().await.as_deref(), Some("expired"));
    fixture
        .nothing_queued(expired, &queued, &fixture.token)
        .await;

    let replaced = fixture.receipt(fixture.forge.clock.now()).await;
    let daemon = fixture.replace_enrollment().await;
    let queued = fixture.queue(replaced, ENVIRONMENT).await;
    assert_eq!(fixture.refusal().await.as_deref(), Some("machine_changed"));
    fixture.nothing_queued(replaced, &queued, &daemon).await;

    let withdrawn = fixture.receipt(fixture.forge.clock.now()).await;
    let revoked = fixture
        .forge
        .kit
        .post(
            "mutation($id: ID!) { revokeApiKey(id: $id) }",
            json!({"id": fixture.requester}),
        )
        .await;
    assert!(revoked["data"]["revokeApiKey"].is_string(), "{revoked}");
    let queued = fixture.queue(withdrawn, ENVIRONMENT).await;
    assert_eq!(
        fixture.refusal().await.as_deref(),
        Some("requester_withdrawn")
    );
    fixture.nothing_queued(withdrawn, &queued, &daemon).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(
        path = "../../../../../../fixtures",
        scripts("devices", "hosting_delivery")
    )
)]
async fn h178_queue_of_an_installation_bound_elsewhere_is_refused_before_sealing(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    stage(&fixture.forge, &sha(7), COMPOSE);
    let application = fixture.receipt(fixture.forge.clock.now()).await;
    sqlx::query(
        "INSERT INTO jobs.application_machines (application_id, device_id, history_known)
         VALUES ($1, $2::uuid, true)",
    )
    .bind(application)
    .bind(DOCKER_HOST)
    .execute(&pool)
    .await
    .unwrap();
    // The existing Hub refuses this service change before the files exist.
    let queued = fixture.queue(application, ENVIRONMENT).await;
    assert_eq!(
        queued["errors"][0]["extensions"]["code"], "CONFLICT",
        "{queued}"
    );
    assert_eq!(fixture.refusal().await, None);
    assert_eq!(fixture.custody(application).await, [0, 0, 1, 0, 0]);
    assert_eq!(
        fixture.claim(&fixture.token).await.0,
        StatusCode::NO_CONTENT
    );
}
