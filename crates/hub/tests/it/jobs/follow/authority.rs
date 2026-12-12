use super::*;

#[sqlx::test(
    migrations = "./migrations",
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
        work_post(&hub, "report", &daemon, &chunk(id).to_string(), true)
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
    migrations = "./migrations",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h92_reenrollment_retires_the_old_ring_and_cannot_requeue_the_request(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let original = hub.token_for(PVE_01).await;
    let (request, receipt) = started(&hub).await;
    let id = &receipt["followId"];
    claim(&hub, &original).await;
    assert_eq!(
        work_post(&hub, "report", &original, &chunk(id).to_string(), true)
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
        work_post(&hub, "report", &next, &chunk(id).to_string(), true)
            .await
            .1["error"],
        "NOT_HOLDER"
    );
}
