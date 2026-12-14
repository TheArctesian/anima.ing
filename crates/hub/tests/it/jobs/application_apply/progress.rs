//! HSE-025, R-825: the installs of a device that run, and the step lines of one, closed to an API key.
use super::{COMPOSE, ENVIRONMENT, PVE_01, PgPool, StatusCode, Work, hosting, json, report_of};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn the_installs_of_a_device_list_with_their_step_lines_for_an_operator_only(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let supported = hosting(PVE_01, &json!([]));
    assert_eq!(
        work.claim(&daemon, &supported).await.0,
        StatusCode::NO_CONTENT
    );
    let queued = work
        .daemons
        .operate(
            "mutation($input: ApplicationApplyInput!) { queueApplicationApply(input:$input) { id } }",
            json!({"input":{"deviceId":PVE_01,"composeFile":COMPOSE,"environmentFile":ENVIRONMENT}}),
        )
        .await;
    let id = queued["data"]["queueApplicationApply"]["id"].clone();
    let (claimed, item) = work.claim(&daemon, &supported).await;
    assert_eq!(claimed, StatusCode::OK, "{queued} {item}");
    let mut report = report_of(&item, "preparing");
    report["log"] = json!({"from":0,"text":"application_apply step=fetch_files\n"});
    let answer = work.report(&daemon, &report).await;
    assert_eq!(answer.0, StatusCode::OK, "{:?}", answer.1);

    let listed = work
        .daemons
        .operate(
            "query($device:ID!) { applicationApplies(deviceId:$device) { id state log } }",
            json!({"device":PVE_01}),
        )
        .await;
    assert_eq!(
        listed["data"]["applicationApplies"],
        json!([{"id":id,"state":"preparing","log":"application_apply step=fetch_files\n"}]),
        "{listed}"
    );

    let key = work
        .daemons
        .operate(
            "mutation($input:ApiKeyInput!) { createApiKey(input:$input) { secret } }",
            json!({"input":{"name":"apply-read","scope":"READ","madeFor":"USER",
            "expiresAt":work.now() + chrono::TimeDelta::days(14)}}),
        )
        .await;
    let bearer = key["data"]["createApiKey"]["secret"].as_str().unwrap();
    let states = work
        .daemons
        .graphql(
            Some(bearer),
            "query($id:ID!) { applicationApply(id:$id) { state } }",
            json!({"id":id}),
        )
        .await;
    assert_eq!(
        states["data"]["applicationApply"]["state"], "preparing",
        "{states}"
    );
    let log = work
        .daemons
        .graphql(
            Some(bearer),
            "query($id:ID!) { applicationApply(id:$id) { log } }",
            json!({"id":id}),
        )
        .await;
    assert_eq!(log["errors"][0]["extensions"]["code"], "FORBIDDEN", "{log}");
    assert!(!log.to_string().contains("fetch_files"));
    let job = work
        .daemons
        .graphql(
            Some(bearer),
            "query($id:ID!) { job(id:$id) { log } }",
            json!({"id":id}),
        )
        .await;
    assert_eq!(job["data"]["job"]["log"], "", "{job}");
}
