//! HOST-070, K10 Section 6.4.6: the cancel of an apply that waits or pulls, and its refusal once
//! the machine began the stop of the project or when its holder cannot cancel.
use super::{
    COMPOSE, ENVIRONMENT, PVE_01, PgPool, StatusCode, Value, Work, deny, fetch_for, final_report,
    hosting, json, released, report_of,
};

const CANCEL: &str = "mutation($id:ID!) { cancelApplicationApply(id:$id) {
    apply { state reason step cancellable cancel queuedAt } refusal } }";

async fn queued(work: &Work) -> Value {
    let queued = work
        .daemons
        .operate(
            "mutation($input: ApplicationApplyInput!) { queueApplicationApply(input:$input) { id cancellable step } }",
            json!({"input":{"deviceId":PVE_01,"composeFile":COMPOSE,"environmentFile":ENVIRONMENT}}),
        )
        .await;
    let apply = &queued["data"]["queueApplicationApply"];
    assert_eq!(apply["cancellable"], true, "{queued}");
    assert_eq!(apply["step"], Value::Null, "{queued}");
    apply["id"].clone()
}

async fn cancel(work: &Work, id: &Value) -> Value {
    let answer = work.daemons.operate(CANCEL, json!({"id":id})).await;
    answer["data"]["cancelApplicationApply"].clone()
}

/// The claim of a daemon whose applications program can cancel an apply (version 0.13).
fn cancelling_claim() -> Value {
    let mut claim = hosting(PVE_01, &json!([]));
    claim["applicationApplyCancelV1"] = json!(true);
    claim
}

/// The answer to a report that holds `steps` in its log.
async fn reported(work: &Work, daemon: &str, item: &Value, (state, steps): (&str, &str)) -> Value {
    let mut report = report_of(item, state);
    if !steps.is_empty() {
        report["log"] = json!({"from":0,"text":steps});
    }
    let (status, answer) = work.report(daemon, &report).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_070_an_apply_that_waits_ends_cancelled_at_once_and_a_second_cancel_is_refused(
    pool: PgPool,
) {
    let work = Work::new(&pool).await;
    let id = queued(&work).await;
    let cancelled = cancel(&work, &id).await;
    assert_eq!(cancelled["refusal"], Value::Null, "{cancelled}");
    assert_eq!(cancelled["apply"]["state"], "stopped");
    assert_eq!(cancelled["apply"]["reason"], "cancelled");
    assert_eq!(cancelled["apply"]["cancel"], "CANCELLED");
    assert_eq!(cancelled["apply"]["cancellable"], false);
    assert!(cancelled["apply"]["queuedAt"].is_string());
    let again = cancel(&work, &id).await;
    assert_eq!(again["refusal"], "ENDED", "{again}");
    let daemon = work.daemons.token_for(PVE_01).await;
    let claim = work.claim(&daemon, &hosting(PVE_01, &json!([]))).await;
    assert_eq!(
        claim.0,
        StatusCode::NO_CONTENT,
        "a cancelled apply is not claimed"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_070_a_held_apply_gets_the_stop_and_ends_cancelled_from_its_report(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let id = queued(&work).await;
    let (status, item) = work.claim(&daemon, &cancelling_claim()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(item["applicationApplyCancelV1"], true, "{item}");
    let steps = "application_apply step=fetch_files\napplication_apply step=stage\n";
    reported(&work, &daemon, &item, ("preparing", steps)).await;
    let asked = cancel(&work, &id).await;
    assert_eq!(asked["refusal"], Value::Null, "{asked}");
    assert_eq!(asked["apply"]["cancel"], "ASKED");
    assert_eq!(asked["apply"]["step"], "stage");
    assert_eq!(asked["apply"]["cancellable"], false);
    let answer = reported(&work, &daemon, &item, ("preparing", "")).await;
    assert_eq!(answer["stop"], json!({"reason":"cancel"}), "{answer}");
    let mut stopped = final_report(&item, "stopped");
    stopped["result"]["cause"] = json!("cancelled");
    assert_eq!(work.report(&daemon, &stopped).await.0, StatusCode::OK);
    let status = work
        .daemons
        .operate(
            "query($id:ID!) { applicationApply(id:$id) { state reason cancel } }",
            json!({"id":id}),
        )
        .await;
    assert_eq!(
        status["data"]["applicationApply"],
        json!({"state":"stopped","reason":"cancelled","cancel":"CANCELLED"}),
        "{status}"
    );
}

/// The stop reasons that the hub before migration 1135 reads from `jobs.jobs.stop_reason`: the
/// `StopReason` of daemon-core before K10 version 0.13 (ROL-034).
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum PreviousStopReason {
    Operator,
    RunnersOff,
    Update,
    Superseded,
    Expired,
}

/// The stop reason of each row of `jobs.jobs`, as the hub before migration 1135 reads it.
async fn previous_stops(pool: &PgPool) -> Vec<Option<PreviousStopReason>> {
    let words: Vec<Option<String>> = sqlx::query_scalar("SELECT stop_reason FROM jobs.jobs")
        .fetch_all(pool)
        .await
        .unwrap();
    words
        .into_iter()
        .map(|word| word.map(|word| serde_json::from_value(Value::String(word)).unwrap()))
        .collect()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_070_the_hub_before_1135_reads_each_row_while_a_cancel_is_open(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let id = queued(&work).await;
    let (_, item) = work.claim(&daemon, &cancelling_claim()).await;
    reported(
        &work,
        &daemon,
        &item,
        ("preparing", "application_apply step=fetch_files\n"),
    )
    .await;
    assert_eq!(cancel(&work, &id).await["apply"]["cancel"], "ASKED");
    let answer = reported(&work, &daemon, &item, ("preparing", "")).await;
    assert_eq!(answer["stop"], json!({"reason":"cancel"}), "{answer}");
    let stops = previous_stops(&pool).await;
    assert!(
        stops.iter().all(Option::is_none),
        "an open cancel is not a stop reason: {stops:?}"
    );
    work.daemons
        .operate("mutation($id:ID!) { stopJob(id:$id) }", json!({"id":id}))
        .await;
    assert!(matches!(
        previous_stops(&pool).await[..],
        [Some(PreviousStopReason::Operator)]
    ));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_070_an_apply_with_an_open_cancel_gets_no_more_files(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let id = queued(&work).await;
    let (_, item) = work.claim(&daemon, &cancelling_claim()).await;
    reported(
        &work,
        &daemon,
        &item,
        ("preparing", "application_apply step=fetch_files\n"),
    )
    .await;
    released(&work, &daemon, &fetch_for(&item, "compose_file"), COMPOSE).await;
    assert_eq!(cancel(&work, &id).await["apply"]["cancel"], "ASKED");
    deny(&work, &daemon, &fetch_for(&item, "environment_file")).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_070_once_the_project_stops_a_cancel_is_refused_and_changes_nothing(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let id = queued(&work).await;
    let (_, item) = work.claim(&daemon, &cancelling_claim()).await;
    let first = "application_apply step=fetch_files\n";
    reported(&work, &daemon, &item, ("preparing", first)).await;
    let mut running = report_of(&item, "running");
    running["log"] = json!({"from":first.len(),
        "text":"application_apply step=pull_and_start\napplication_apply step=start\n"});
    let (status, answer) = work.report(&daemon, &running).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let refused = cancel(&work, &id).await;
    assert_eq!(refused["refusal"], "PROJECT_STOPPED", "{refused}");
    assert_eq!(refused["apply"]["state"], "running");
    assert_eq!(refused["apply"]["step"], "start");
    assert_eq!(refused["apply"]["cancel"], Value::Null);
    let answer = reported(&work, &daemon, &item, ("running", "")).await;
    assert_eq!(answer["stop"], Value::Null, "{answer}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_070_an_older_holder_gets_no_mark_and_its_apply_is_not_cancellable(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let id = queued(&work).await;
    let (_, item) = work.claim(&daemon, &hosting(PVE_01, &json!([]))).await;
    assert!(item.get("applicationApplyCancelV1").is_none(), "{item}");
    reported(
        &work,
        &daemon,
        &item,
        ("preparing", "application_apply step=fetch_files\n"),
    )
    .await;
    let refused = cancel(&work, &id).await;
    assert_eq!(refused["refusal"], "NOT_CANCELLABLE", "{refused}");
    assert_eq!(refused["apply"]["cancellable"], false);
    assert_eq!(refused["apply"]["cancel"], Value::Null);
    let answer = reported(&work, &daemon, &item, ("preparing", "")).await;
    assert_eq!(answer["stop"], Value::Null, "{answer}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_070_a_later_stop_of_the_operator_replaces_a_cancel(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let id = queued(&work).await;
    let (_, item) = work.claim(&daemon, &cancelling_claim()).await;
    reported(
        &work,
        &daemon,
        &item,
        ("preparing", "application_apply step=fetch_files\n"),
    )
    .await;
    assert_eq!(cancel(&work, &id).await["apply"]["cancel"], "ASKED");
    let stopped = work
        .daemons
        .operate("mutation($id:ID!) { stopJob(id:$id) }", json!({"id":id}))
        .await;
    assert_eq!(stopped["data"]["stopJob"], true, "{stopped}");
    let answer = reported(&work, &daemon, &item, ("preparing", "")).await;
    assert_eq!(answer["stop"], json!({"reason":"operator"}), "{answer}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn host_070_an_api_key_cannot_cancel_an_apply(pool: PgPool) {
    let work = Work::new(&pool).await;
    let id = queued(&work).await;
    let key = work
        .daemons
        .operate(
            "mutation($input:ApiKeyInput!) { createApiKey(input:$input) { secret } }",
            json!({"input":{"name":"apply-write","scope":"WRITE","madeFor":"USER",
            "expiresAt":work.now() + chrono::TimeDelta::days(14)}}),
        )
        .await;
    let bearer = key["data"]["createApiKey"]["secret"].as_str().unwrap();
    let answer = work
        .daemons
        .graphql(Some(bearer), CANCEL, json!({"id":id}))
        .await;
    assert_eq!(
        answer["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{answer}"
    );
    let status = work
        .daemons
        .operate(
            "query($id:ID!) { applicationApply(id:$id) { state } }",
            json!({"id":id}),
        )
        .await;
    assert_eq!(
        status["data"]["applicationApply"]["state"], "queued",
        "{status}"
    );
}
