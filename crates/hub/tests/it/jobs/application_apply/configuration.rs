//! H89 transports only fresh, scoped configuration from a negotiated signed settlement.

mod fences;
mod interoperability;

use anima_hub::fleet::events::Actor;
use chrono::TimeDelta;

use super::{
    APPLICATION, PVE_01, PgPool, StatusCode, Value, Work, enqueue, final_report, hosting, json,
    preparing, report_of,
};

const READ: &str = "query($app: ID!, $device: ID!) {
    picked: managedApplicationConfig(applicationId: $app, deviceId: $device) {
      applicationId deviceId state recorded { version recordedAt services { service restartPolicy { mode failureLimit } } }
    }
}";
const CREATE: &str = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) {
    secret key { id applicationConfiguration { applicationId deviceId expiresAt } }
} }";

async fn read(work: &Work, bearer: Option<&str>, device: &str) -> Value {
    let variables = json!({"app":APPLICATION,"device":device});
    match bearer {
        Some(token) => work.daemons.graphql(Some(token), READ, variables).await,
        None => work.daemons.operate(READ, variables).await,
    }
}

async fn issue(work: &Work, name: &str, scoped: bool) -> Value {
    let mut input = json!({"name":name,"scope":"WRITE","madeFor":"AGENT","expiresAt":work.now()+TimeDelta::hours(2)});
    if scoped {
        input["permissions"] = json!(["APPLICATION_CONFIGURATION"]);
        input["applicationConfiguration"] = json!([{
            "applicationId":APPLICATION,"deviceId":PVE_01,"expiresAt":work.now()+TimeDelta::minutes(10),
        }]);
    }
    work.daemons.operate(CREATE, json!({"input":input})).await
}

async fn begin(work: &Work, daemon: &str, kind: &str, capable: bool) -> Value {
    begin_negotiated(work, daemon, kind, (capable, capable)).await
}

async fn begin_negotiated(
    work: &Work,
    daemon: &str,
    kind: &str,
    (capable, expected): (bool, bool),
) -> Value {
    let mut offer = hosting(PVE_01, &json!([]));
    offer["types"] = json!([kind]);
    if capable {
        offer["applicationConfigurationV1"] = json!(true);
    }
    let (status, item) = work.claim(daemon, &offer).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["type"], kind);
    assert_eq!(
        item.get("applicationConfigurationV1")
            .and_then(Value::as_bool),
        expected.then_some(true)
    );
    preparing(work, daemon, &item).await;
    for phase in ["running", "finishing"] {
        assert_eq!(
            work.report(daemon, &report_of(&item, phase)).await.0,
            StatusCode::OK
        );
    }
    item
}

fn result(item: &Value, proof: Option<(&str, Value)>) -> Value {
    let mut result = final_report(item, "done");
    result["result"]["health"] = json!("healthy");
    if item["type"] == "application_back" {
        result["result"]["dataNotRestored"] = json!(false);
    }
    if let Some((mode, failure_limit)) = proof {
        result["applicationConfiguration"] = json!({
            "services":[{"service":"web","restartPolicy":{"mode":mode,"failureLimit":failure_limit}}]
        });
    }
    result
}

async fn selected(work: &Work, bearer: Option<&str>, state: &str) -> Value {
    let response = read(work, bearer, PVE_01).await;
    let selected = response["data"]["picked"].clone();
    assert_eq!(selected["state"], state, "{response}");
    selected
}

async fn apply(work: &Work, daemon: &str, kind: &str, proof: (&str, Value)) -> Value {
    let item = begin(work, daemon, kind, true).await;
    selected(work, None, "RECONCILING").await;
    let answer = work.report(daemon, &result(&item, Some(proof))).await;
    assert_eq!(answer.0, StatusCode::OK, "{answer:?}");
    item
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h89_current_configuration_tracks_signed_apply_and_back_without_generic_leakage(
    pool: PgPool,
) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let no_proof = issue(&work, "premature", true).await;
    assert_eq!(
        no_proof["errors"][0]["extensions"]["code"], "VALIDATION",
        "{no_proof}"
    );
    let first = apply(
        &work,
        &daemon,
        "application_apply",
        ("on_failure", json!("0")),
    )
    .await;
    let recorded = selected(&work, None, "RECORDED").await;
    let version = recorded["recorded"]["version"].clone();
    assert_eq!(
        recorded["recorded"]["services"][0]["restartPolicy"]["failureLimit"],
        "0"
    );

    let issued = issue(&work, "h89-scoped", true).await;
    let key = issued["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("{issued}"));
    let unscoped = issue(&work, "h89-ordinary", false).await;
    let ordinary = unscoped["data"]["createApiKey"]["secret"].as_str().unwrap();
    assert_eq!(selected(&work, Some(key), "RECORDED").await, recorded);
    assert_eq!(
        read(&work, Some(ordinary), PVE_01).await["errors"][0]["extensions"]["code"],
        "FORBIDDEN"
    );
    assert!(read(&work, Some(key), super::DOCKER_HOST).await["data"]["picked"].is_null());

    work.daemons.clock.advance(TimeDelta::seconds(9));
    enqueue(&work, PVE_01, (false, Actor::for_tests()))
        .await
        .unwrap();
    apply(&work, &daemon, "application_apply", ("always", Value::Null)).await;
    let updated = selected(&work, Some(key), "RECORDED").await;
    assert_ne!(updated["recorded"]["version"], version);
    assert_eq!(
        updated["recorded"]["services"][0]["restartPolicy"]["mode"],
        "ALWAYS"
    );
    let old = work
        .report(&daemon, &result(&first, Some(("no", Value::Null))))
        .await;
    assert_eq!(old.0, StatusCode::OK);
    assert_eq!(selected(&work, Some(key), "RECORDED").await, updated);
    back_and_revoke(
        &work,
        &daemon,
        key,
        (&version, &updated["recorded"]["version"]),
    )
    .await;
}

async fn back_and_revoke(work: &Work, daemon: &str, key: &str, (first, second): (&Value, &Value)) {
    let requested = work
        .daemons
        .operate(
            "mutation($id:ID!) { queueApplicationBack(applicationId:$id) { id } }",
            json!({"id":APPLICATION}),
        )
        .await;
    assert!(
        requested["data"]["queueApplicationBack"]["id"].is_string(),
        "{requested}"
    );
    let back = apply(work, daemon, "application_back", ("on_failure", json!("0"))).await;
    let recorded = selected(work, Some(key), "RECORDED").await;
    assert_ne!(&recorded["recorded"]["version"], first);
    assert_ne!(&recorded["recorded"]["version"], second);
    let job: Value = sqlx::query_scalar("SELECT result FROM jobs.jobs WHERE id::text = $1")
        .bind(back["id"].as_str().unwrap())
        .fetch_one(&work.pool)
        .await
        .unwrap();
    assert!(job.is_object(), "{job}");
    assert!(job.get("applicationConfiguration").is_none());

    let denied = work
        .daemons
        .operate(
            "mutation($id:ID!) { revokeDaemonToken(deviceId:$id) { id } }",
            json!({"id":PVE_01}),
        )
        .await;
    assert!(
        denied["data"]["revokeDaemonToken"]["id"].is_string(),
        "{denied}"
    );
    assert!(read(work, Some(key), PVE_01).await["data"]["picked"].is_null());
    selected(work, None, "UNAVAILABLE").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h89_omitted_or_expired_evidence_never_replays_a_prior_declaration(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let until = work.now() + TimeDelta::minutes(2);
    sqlx::query("UPDATE metrics.daemons SET expires_at = $2 WHERE device_id::text = $1")
        .bind(PVE_01)
        .bind(until)
        .execute(&pool)
        .await
        .unwrap();
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    apply(&work, &daemon, "application_apply", ("always", Value::Null)).await;
    work.daemons.clock.advance(TimeDelta::minutes(2));
    selected(&work, None, "UNAVAILABLE").await;
    assert_eq!(
        issue(&work, "after-deadline", true).await["errors"][0]["extensions"]["code"],
        "VALIDATION"
    );

    // Ordinary token renewal extends bearer validity, not the deadline on prior evidence.
    sqlx::query("UPDATE metrics.daemons SET expires_at = $2 WHERE device_id::text = $1")
        .bind(PVE_01)
        .bind(work.now() + TimeDelta::hours(1))
        .execute(&pool)
        .await
        .unwrap();
    selected(&work, None, "UNAVAILABLE").await;
    enqueue(&work, PVE_01, (false, Actor::for_tests()))
        .await
        .unwrap();
    let old = begin(&work, &daemon, "application_apply", false).await;
    assert_eq!(
        work.report(&daemon, &result(&old, None)).await.0,
        StatusCode::OK
    );
    selected(&work, None, "UNAVAILABLE").await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h89_persistent_unlinked_command_line_is_refused(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    apply(&work, &daemon, "application_apply", ("always", Value::Null)).await;
    let issued = work
        .daemons
        .operate(
            "mutation { issueCommandLineToken(computer: \"configuration-synthetic\") { token } }",
            json!({}),
        )
        .await;
    let bearer = issued["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .expect("linked credential");
    selected(&work, Some(bearer), "RECORDED").await;
    sqlx::query("UPDATE access.api_tokens SET parent_id = NULL, expires_at = NULL WHERE kind = 'command_line' AND computer = 'configuration-synthetic'")
        .execute(&pool).await.unwrap();
    let ordinary_root = work
        .daemons
        .graphql(Some(bearer), "{ me { username } }", json!({}))
        .await;
    assert!(
        ordinary_root["data"]["me"]["username"].is_string(),
        "{ordinary_root}"
    );
    let denied = read(&work, Some(bearer), PVE_01).await;
    assert_eq!(
        denied["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{denied}"
    );
    assert!(denied["data"]["picked"].is_null(), "{denied}");
}
