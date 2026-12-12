//! The work of an application, newest first, with the person who queued each item, and the notice
//! of a failed update to each channel that is on by default (HOST-036, NOT-001; R-691).
use serde_json::Value;

use super::{
    COMPOSE, ENVIRONMENT, PVE_01, PgPool, StatusCode, Work, final_report, hosting, json, preparing,
    report_of,
};

const QUEUE: &str = "mutation($input: ApplicationApplyInput!) { queueApplicationApply(input:$input) { id applicationId } }";
const WORK: &str = "query($id: ID!, $first: Int, $after: String) { applicationWork(applicationId: $id, first: $first, after: $after) { nodes { id kind state reason queuedAt endedAt actorName } pageInfo { hasNextPage endCursor } } }";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_036_each_item_has_its_result_and_actor_and_a_failed_update_notifies(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    for (name, on) in [("Phone", true), ("Quiet", false)] {
        let created = work
            .daemons
            .operate(
                "mutation($input: NotificationChannelInput!) { createNotificationChannel(input: $input) { id } }",
                json!({"input":{"name":name,"onByDefault":on,"settings":{"webhook":{"url":"https://hooks.example.test/anima","method":"POST","headers":[]}}}}),
            )
            .await;
        assert!(created["errors"].is_null(), "{created}");
    }
    let supported = hosting(PVE_01, &json!([]));
    assert_eq!(
        work.claim(&daemon, &supported).await.0,
        StatusCode::NO_CONTENT
    );

    let input = |application: &Value| json!({"input":{"deviceId":PVE_01,"applicationId":application,"composeFile":COMPOSE,"environmentFile":ENVIRONMENT}});
    let install = work.daemons.operate(QUEUE, input(&Value::Null)).await;
    let install = &install["data"]["queueApplicationApply"];
    let application = install["applicationId"].clone();
    let (_, item) = work.claim(&daemon, &supported).await;
    preparing(&work, &daemon, &item).await;
    for state in ["running", "finishing"] {
        assert_eq!(
            work.report(&daemon, &report_of(&item, state)).await.0,
            StatusCode::OK
        );
    }
    let mut done = final_report(&item, "done");
    done["result"]["health"] = json!("healthy");
    assert_eq!(work.report(&daemon, &done).await.0, StatusCode::OK);
    assert_eq!(
        outbox(&pool).await,
        Vec::<(String, Value)>::new(),
        "a done install sends nothing"
    );

    let update = work.daemons.operate(QUEUE, input(&application)).await;
    let update = &update["data"]["queueApplicationApply"];
    let (_, item) = work.claim(&daemon, &supported).await;
    preparing(&work, &daemon, &item).await;
    let mut failed = final_report(&item, "failed");
    failed["result"]["cause"] = json!("limit_disk");
    assert_eq!(work.report(&daemon, &failed).await.0, StatusCode::OK);

    let page = work
        .daemons
        .operate(WORK, json!({"id":application,"first":20}))
        .await;
    let nodes = &page["data"]["applicationWork"]["nodes"];
    let user = crate::hub::USERNAME;
    assert_eq!(nodes[0]["id"], update["id"], "{page}");
    assert_eq!(
        (
            &nodes[0]["kind"],
            &nodes[0]["state"],
            &nodes[0]["reason"],
            &nodes[0]["actorName"]
        ),
        (
            &json!("UPDATE"),
            &json!("FAILED"),
            &json!("limit_disk"),
            &json!(user)
        )
    );
    assert_eq!(nodes[1]["id"], install["id"]);
    assert_eq!(
        (
            &nodes[1]["kind"],
            &nodes[1]["state"],
            &nodes[1]["reason"],
            &nodes[1]["actorName"]
        ),
        (
            &json!("INSTALL"),
            &json!("DONE"),
            &Value::Null,
            &json!(user)
        )
    );
    assert!(nodes[1]["endedAt"].is_string() && nodes[1]["queuedAt"].is_string());
    assert!(!page.to_string().contains("synthetic-apply-credential"));

    let first = work
        .daemons
        .operate(WORK, json!({"id":application,"first":1}))
        .await;
    let first = &first["data"]["applicationWork"];
    assert_eq!(first["pageInfo"]["hasNextPage"], true);
    let next = work
        .daemons
        .operate(
            WORK,
            json!({"id":application,"first":1,"after":first["pageInfo"]["endCursor"]}),
        )
        .await;
    assert_eq!(
        next["data"]["applicationWork"]["nodes"][0]["id"],
        install["id"]
    );

    let notices = outbox(&pool).await;
    assert_eq!(
        notices.len(),
        1,
        "only the channel that is on by default: {notices:?}"
    );
    let (channel, payload) = &notices[0];
    assert_eq!(channel, "Phone");
    let project = format!("anima-{}", application.as_str().unwrap().replace('-', ""));
    let machine: String =
        sqlx::query_scalar("SELECT name FROM devices.devices WHERE id = $1::uuid")
            .bind(PVE_01)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(payload["title"], format!("The update of {project} failed"));
    let body = payload["body"].as_str().unwrap();
    assert!(
        body.contains(&machine) && body.contains("limit_disk"),
        "{body}"
    );
    assert!(!body.contains("synthetic-apply-credential") && !body.contains("example/web"));

    let key = work
        .daemons
        .operate(
            "mutation($input:ApiKeyInput!) { createApiKey(input:$input) { secret } }",
            json!({"input":{"name":"history-read","scope":"READ","madeFor":"USER",
            "expiresAt":work.now() + chrono::TimeDelta::days(14)}}),
        )
        .await;
    let bearer = key["data"]["createApiKey"]["secret"].as_str().unwrap();
    let refused = work
        .daemons
        .graphql(Some(bearer), WORK, json!({"id":application}))
        .await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{refused}"
    );
    assert!(!refused.to_string().contains(user));
}

async fn outbox(pool: &PgPool) -> Vec<(String, Value)> {
    sqlx::query_as(
        "SELECT channel.name, row.payload FROM notifications.outbox row
         JOIN notifications.channels channel ON channel.id = row.channel_id
         WHERE row.kind = 'application_failed' ORDER BY channel.name",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h82_safe_history_projection_preserves_the_existing_token_boundary(pool: PgPool) {
    let work = Work::new(&pool).await;
    let issued = work
        .daemons
        .operate(
            "mutation { issueCommandLineToken(computer: \"history-fixture\") { token } }",
            json!({}),
        )
        .await;
    let linked = issued["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .expect("the linked CommandLine fixture");
    let key = work
        .daemons
        .operate(
            "mutation($input:ApiKeyInput!) { createApiKey(input:$input) { secret } }",
            json!({"input":{"name":"history-agent","scope":"WRITE","madeFor":"AGENT",
            "expiresAt":work.now() + chrono::TimeDelta::days(14)}}),
        )
        .await;
    let agent = key["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("the ordinary API key fixture");
    let safe = "query($id: ID!) { applicationWork(applicationId: $id, first: 1) {
        nodes { id kind state reason queuedAt endedAt } pageInfo { hasNextPage endCursor }
    }}";
    let variables = json!({"id":uuid::Uuid::nil()});
    let observed = work
        .daemons
        .graphql(Some(linked), safe, variables.clone())
        .await;
    assert_eq!(
        observed["data"]["applicationWork"]["nodes"],
        json!([]),
        "{observed}"
    );
    let denied = work.daemons.graphql(Some(agent), safe, variables).await;
    assert_eq!(
        denied["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{denied}"
    );
}
