//! The operator can submit files, and status exposes the result without them.
use super::{
    COMPOSE, ENVIRONMENT, PVE_01, PgPool, StatusCode, Work, final_report, hosting, json, preparing,
    set_device_work,
};
use crate::daemon::harness::MAC_OFFICE_1;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn operator_apply_returns_status_without_either_input_file(pool: PgPool) {
    let work = Work::new(&pool).await;
    let query = "mutation($input: ApplicationApplyInput!) { queueApplicationApply(input:$input) { id applicationId deviceId state reason health } }";
    let input =
        json!({"input":{"deviceId":PVE_01,"composeFile":COMPOSE,"environmentFile":ENVIRONMENT}});
    let key = work
        .daemons
        .operate(
            "mutation($input:ApiKeyInput!) { createApiKey(input:$input) { secret } }",
            json!({"input":{"name":"apply-management","scope":"WRITE","madeFor":"USER",
            "expiresAt":work.now() + chrono::TimeDelta::days(14)}}),
        )
        .await;
    let bearer = key["data"]["createApiKey"]["secret"].as_str().unwrap();
    let forbidden = work
        .daemons
        .graphql(Some(bearer), query, input.clone())
        .await;
    assert_eq!(forbidden["errors"][0]["extensions"]["code"], "FORBIDDEN");
    assert!(!forbidden.to_string().contains("synthetic-apply-credential"));
    let queued: i64 = sqlx::query_scalar("SELECT count(*) FROM jobs.jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(queued, 0);

    let daemon = work.daemons.token_for(PVE_01).await;
    let supported = hosting(PVE_01, &json!([]));
    assert_eq!(
        work.claim(&daemon, &supported).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(targets(&work).await, json!([{"id":PVE_01}]));

    for cause in ["secret_failed", "migration_held"] {
        let reply = work.daemons.operate(query, input.clone()).await;
        let accepted = &reply["data"]["queueApplicationApply"];
        check_result(&work, (bearer, &daemon), (&supported, accepted), cause).await;
        assert!(!reply.to_string().contains("synthetic-apply-credential"));
    }
}

async fn check_result(
    work: &Work,
    (bearer, daemon): (&str, &str),
    (supported, accepted): (&serde_json::Value, &serde_json::Value),
    cause: &str,
) {
    assert_eq!(accepted["deviceId"], PVE_01, "{accepted}");
    assert_eq!(accepted["state"], "queued");
    assert!(accepted["applicationId"].as_str().is_some());

    let (_, item) = work.claim(daemon, supported).await;
    assert_eq!(item["id"], accepted["id"]);
    preparing(work, daemon, &item).await;
    let mut report = final_report(&item, "failed");
    report["result"]["cause"] = json!(cause);
    assert_eq!(work.report(daemon, &report).await.0, StatusCode::OK);

    let result = work
        .daemons
        .graphql(
            Some(bearer),
            "query($id:ID!) { applicationApply(id:$id) { id state reason applicationId } }",
            json!({"id":accepted["id"]}),
        )
        .await;
    let found = &result["data"]["applicationApply"];
    assert_eq!(found["applicationId"], accepted["applicationId"]);
    assert_eq!(found["state"], "failed");
    assert_eq!(found["reason"], cause);
    assert!(!result.to_string().contains("synthetic-apply-credential"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h60_a_catalogue_install_queues_the_entry_with_a_new_value_for_each_generated_variable(
    pool: PgPool,
) {
    let work = Work::new(&pool).await;
    let query = "mutation($device: ID!) { installCatalogueEntry(entryId: \"dawarich\", \
        deviceId: $device) { refusal apply { id deviceId state } } }";
    let reply = work.daemons.operate(query, json!({"device":PVE_01})).await;
    let install = &reply["data"]["installCatalogueEntry"];
    assert!(install["refusal"].is_null(), "{reply}");
    assert_eq!(install["apply"]["deviceId"], PVE_01);
    assert_eq!(install["apply"]["state"], "queued");

    let daemon = work.daemons.token_for(PVE_01).await;
    let (_, item) = work.claim(&daemon, &hosting(PVE_01, &json!([]))).await;
    assert_eq!(item["id"], install["apply"]["id"]);
    preparing(&work, &daemon, &item).await;
    let fetch = super::fetch_for(&item, "environment_file");
    let (status, body) = work.post("secret", Some(&daemon), &fetch).await;
    assert_eq!(status, StatusCode::OK);
    let environment = body["value"].as_str().unwrap_or_default();
    for name in ["DATABASE_PASSWORD", "SECRET_KEY_BASE"] {
        let prefix = format!("{name}=");
        let value = environment
            .lines()
            .find_map(|line| line.strip_prefix(prefix.as_str()));
        assert!(
            value.is_some_and(|value| value.len() == 64),
            "{name} has no new value"
        );
    }
}

/// H176: the Compose advertisement that readiness shows is a recent applications claim. The
/// Hub's own work switch withholds it; the machine's build and runner switch does not.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h176_the_advertisement_follows_the_hub_switch_and_not_the_build_switch(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let claim = hosting(PVE_01, &json!([]));
    assert_eq!(
        claim["switch"], "off",
        "the build and runner switch is off at the machine"
    );
    let advertised = json!([{ "id": PVE_01 }]);

    assert_eq!(work.claim(&daemon, &claim).await.0, StatusCode::NO_CONTENT);
    assert_eq!(targets(&work).await, advertised);
    work.daemons.clock.advance(chrono::TimeDelta::seconds(31));
    assert_eq!(
        targets(&work).await,
        json!([]),
        "an advertisement older than 30 s"
    );

    set_device_work(&work, false).await;
    assert_eq!(work.claim(&daemon, &claim).await.0, StatusCode::NO_CONTENT);
    assert_eq!(
        targets(&work).await,
        json!([]),
        "the Hub switch withholds a fresh claim"
    );
    set_device_work(&work, true).await;
    assert_eq!(targets(&work).await, advertised);
}

/// H228: a fresh claim that names `application_apply` is not advertised when it fails a hosting
/// condition: `applications` off or no kind `host` (K10 Section 4), or an `os` that is
/// neither Linux nor macOS (H62). The Hub reads the OS of the claim, not `device.os`.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h228_a_claim_that_fails_a_hosting_condition_is_not_advertised(pool: PgPool) {
    let work = Work::new(&pool).await;
    let linux = work.daemons.token_for(PVE_01).await;
    let mac = work.daemons.token_for(MAC_OFFICE_1).await;
    let on = hosting(PVE_01, &json!([]));
    let mut off = on.clone();
    off["applications"] = json!("off");
    let mut no_host = on.clone();
    no_host["kinds"] = json!([]);
    let mut other = hosting(MAC_OFFICE_1, &json!([]));
    other["os"] = json!("windows");
    let only_linux = json!([{ "id": PVE_01 }]);

    assert_eq!(work.claim(&linux, &on).await.0, StatusCode::NO_CONTENT);
    assert_eq!(targets(&work).await, only_linux);
    assert_eq!(work.claim(&linux, &off).await.0, StatusCode::NO_CONTENT);
    assert_eq!(
        targets(&work).await,
        json!([]),
        "a fresh claim with applications off withdraws the advertisement"
    );
    assert_eq!(work.claim(&linux, &on).await.0, StatusCode::NO_CONTENT);
    assert_eq!(targets(&work).await, only_linux);
    assert_eq!(work.claim(&linux, &no_host).await.0, StatusCode::NO_CONTENT);
    assert_eq!(
        targets(&work).await,
        json!([]),
        "a fresh claim without the kind host withdraws the advertisement"
    );

    assert_eq!(work.claim(&linux, &on).await.0, StatusCode::NO_CONTENT);
    assert_eq!(work.claim(&mac, &other).await.0, StatusCode::NO_CONTENT);
    assert_eq!(
        targets(&work).await,
        only_linux,
        "a fresh claim whose os is windows is not advertised"
    );
}

async fn targets(work: &Work) -> serde_json::Value {
    let answer = work
        .daemons
        .operate("{ applicationApplyTargets { id } }", json!({}))
        .await;
    answer["data"]["applicationApplyTargets"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h349_only_linked_cli_sessions_can_apply_and_remove(pool: PgPool) {
    let work = Work::new(&pool).await;
    let issued = work
        .daemons
        .operate(
            "mutation { issueCommandLineToken(computer: \"compose-fixture\") { token } }",
            json!({}),
        )
        .await;
    let token = issued["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .unwrap();
    let apply = "mutation($input: ApplicationApplyInput!) { queueApplicationApply(input:$input) { applicationId } }";
    let remove =
        "mutation($input: ApplicationRemoveInput!) { queueApplicationRemove(input:$input) { id } }";
    let daemon = work.daemons.token_for(PVE_01).await;
    assert_eq!(
        work.claim(&daemon, &hosting(PVE_01, &json!([]))).await.0,
        StatusCode::NO_CONTENT
    );
    let files =
        json!({"input":{"deviceId":PVE_01,"composeFile":COMPOSE,"environmentFile":ENVIRONMENT}});
    let answer = work
        .daemons
        .graphql(Some(token), apply, files.clone())
        .await;
    let app = answer["data"]["queueApplicationApply"]["applicationId"]
        .as_str()
        .unwrap_or_else(|| panic!("apply failed: {answer}"));
    let removal = json!({"input":{"applicationId":app}});
    let result = work
        .daemons
        .graphql(Some(token), remove, removal.clone())
        .await;
    assert!(
        result["data"]["queueApplicationRemove"]["id"].is_string(),
        "{result}"
    );
    sqlx::query("UPDATE access.api_tokens SET parent_id = NULL, expires_at = NULL WHERE kind = 'command_line' AND computer = 'compose-fixture'")
        .execute(&pool).await.unwrap();
    for (query, input) in [(apply, files), (remove, removal)] {
        let denied = work.daemons.graphql(Some(token), query, input).await;
        assert_eq!(denied["errors"][0]["extensions"]["code"], "FORBIDDEN");
    }
}
