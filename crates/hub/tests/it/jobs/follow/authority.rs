use super::*;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h92_linked_cli_reads_its_own_ring_only_while_linked(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let linked = hub
        .operate(
            "mutation { issueCommandLineToken(computer:\"H92 disposable CLI\") { token } }",
            json!({}),
        )
        .await;
    let token = linked["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .unwrap();
    let start = json!({
        "device": PVE_01, "container": "a".repeat(64), "request": Uuid::new_v4(), "tail": 0,
    });
    let response = hub.graphql(Some(token), GQL_START, start).await;
    let id = &response["data"]["startContainerFollow"]["followId"];
    assert!(id.is_string(), "{response}");
    claim(&hub, &daemon).await;
    assert_eq!(
        work_post(&hub, ("report", &daemon), &chunk(id).to_string(), true)
            .await
            .0,
        StatusCode::OK
    );
    let variables = json!({ "followId": id });
    let alternate = hub.operate(GQL_PAGE, variables.clone()).await;
    assert!(!alternate.to_string().contains(CANARY));
    let parsed = hub.graphql(Some(token), GQL_PAGE, variables.clone()).await;
    assert!(parsed.to_string().contains(CANARY));
    sqlx::query("UPDATE access.api_tokens SET parent_id = NULL WHERE kind = 'command_line'")
        .execute(&pool)
        .await
        .unwrap();
    let lost = hub.graphql(Some(token), GQL_PAGE, variables).await;
    assert_eq!(lost["errors"][0]["extensions"]["code"], "FORBIDDEN");
    assert!(!lost.to_string().contains(CANARY));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h92_reenrollment_retires_the_old_ring_and_cannot_requeue_the_request(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let original = hub.token_for(PVE_01).await;
    let (request, receipt) = started(&hub).await;
    let id = &receipt["followId"];
    claim(&hub, &original).await;
    assert_eq!(
        work_post(&hub, ("report", &original), &chunk(id).to_string(), true)
            .await
            .0,
        StatusCode::OK
    );
    let next = hub.token_for(PVE_01).await;
    assert_ne!(original, next);
    let page = hub.operate(GQL_PAGE, json!({ "followId": id })).await;
    assert!(!page.to_string().contains(CANARY));
    let repeated = hub.operate(GQL_START, request).await;
    assert_eq!(repeated["data"]["startContainerFollow"]["followId"], *id);
    assert_eq!(repeated["data"]["startContainerFollow"]["state"], "ENDED");
    assert_eq!(
        work_post(&hub, ("report", &next), &chunk(id).to_string(), true)
            .await
            .1["error"],
        "NOT_HOLDER"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h92_signed_claim_without_the_live_hold_discards_buffered_pages(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (_, receipt) = started(&hub).await;
    let id = &receipt["followId"];
    claim(&hub, &daemon).await;
    let body = chunk(id).to_string();
    assert_eq!(
        work_post(&hub, ("report", &daemon), &body, true).await.0,
        StatusCode::OK
    );
    let page = hub.operate(GQL_PAGE, json!({"followId": id})).await;
    assert!(page.to_string().contains(CANARY));

    let replaced = json!({
        "device": PVE_01, "os": "linux", "architecture": "x86_64", "switch": "off",
        "applications": "on", "types": ["container_follow"], "kinds": ["host"],
        "free": { "memoryBytes": 0, "diskBytes": 0, "slots": 0 }, "holds": [],
        "containerFollowV1": true,
    });
    let reply = work_post(&hub, ("claim", &daemon), &replaced.to_string(), true).await;
    assert_eq!(reply.0, StatusCode::NO_CONTENT, "{:?}", reply.1);
    let read = hub.operate(GQL_PAGE, json!({"followId": id})).await;
    assert_eq!(
        read["data"]["pageContainerFollow"]["receipt"]["reason"],
        "HOLDER_LOST"
    );
    assert!(!read.to_string().contains(CANARY));
    assert_eq!(
        work_post(&hub, ("report", &daemon), &body, true).await.1["error"],
        "NOT_HOLDER"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h89_and_h92_reject_both_private_members_before_consuming_the_chunk(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (_, receipt) = started(&hub).await;
    let id = &receipt["followId"];
    claim(&hub, &daemon).await;

    let chunk = chunk(id).to_string();
    let prefix = chunk.strip_suffix('}').unwrap();
    for suffix in [
        r#","applicationConfiguration":null}"#,
        r#","applicationConfiguration":[]}"#,
        r#","applicationConfiguration":{},"applicationConfiguration":null}"#,
    ] {
        let mixed = format!("{prefix}{suffix}");
        let (_, answer) = work_post(&hub, ("report", &daemon), &mixed, true).await;
        assert_eq!(answer["error"], "MALFORMED");
        assert!(!answer.to_string().contains(CANARY));
    }

    let page = hub.operate(GQL_PAGE, json!({"followId": id})).await;
    assert_eq!(
        page["data"]["pageContainerFollow"]["receipt"]["state"],
        "PENDING"
    );
    assert!(!page.to_string().contains(CANARY));
    let (status, answer) = work_post(&hub, ("report", &daemon), &chunk, true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(answer["nextSourceSequence"], 3);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h89_member_cannot_end_a_known_h92_receipt_by_stripping_it(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (_, receipt) = started(&hub).await;
    let id = &receipt["followId"];
    claim(&hub, &daemon).await;
    assert_eq!(
        work_post(&hub, ("report", &daemon), &chunk(id).to_string(), true)
            .await
            .0,
        StatusCode::OK
    );

    let mixed = json!({
        "id": id, "attempt": 1, "state": "stopped", "applicationConfiguration": null,
    });
    let (_, answer) = work_post(&hub, ("report", &daemon), &mixed.to_string(), true).await;
    assert_eq!(answer["error"], "MALFORMED");
    let page = hub.operate(GQL_PAGE, json!({"followId": id})).await;
    assert!(page.to_string().contains(CANARY));
    let terminal = json!({"id": id, "attempt": 1, "state": "stopped"});
    let (status, _) = work_post(&hub, ("report", &daemon), &terminal.to_string(), true).await;
    assert_eq!(status, StatusCode::OK);
    let ended = hub.operate(GQL_PAGE, json!({"followId": id})).await;
    assert_eq!(
        ended["data"]["pageContainerFollow"]["receipt"]["reason"],
        "STOPPED"
    );
    assert!(!ended.to_string().contains(CANARY));
}
