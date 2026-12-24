//! H89 settings: the recorded version that a settings preview compares belongs to one settled
//! Apply or Back of one installation. Production code only: no settings change exists yet.
use super::{
    super::PVE_01, APPLICATION, Actor, BACK, PgPool, REMOVE, StatusCode, Value, Work, back,
    enqueue, final_report, json, offer, removal, report_of, restarted, settle, start,
};

const READ: &str = "query($app: ID!, $device: ID!) {
    picked: managedApplicationConfig(applicationId: $app, deviceId: $device) {
      state recorded { version services { restartPolicy { mode } } } } }";

async fn read(work: &Work) -> Value {
    let variables = json!({"app":APPLICATION,"device":PVE_01});
    work.daemons.operate(READ, variables).await["data"]["picked"].clone()
}

fn negotiated(kind: &str) -> Value {
    let mut claim = offer(PVE_01, kind);
    claim["applicationConfigurationV1"] = json!(true);
    claim
}

/// A negotiated Apply settles with the signed restart declaration `mode`; returns its version.
async fn recorded(work: &Work, daemon: &str, mode: &str) -> Value {
    enqueue(work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let item = start(work, daemon, &negotiated("application_apply")).await;
    let finishing = work.report(daemon, &report_of(&item, "finishing")).await;
    assert_eq!(finishing.0, StatusCode::OK);
    let mut result = final_report(&item, "done");
    result["result"]["health"] = json!("healthy");
    result["applicationConfiguration"] = json!({
        "services":[{"service":"web","restartPolicy":{"mode":mode,"failureLimit":null}}]
    });
    assert_eq!(work.report(daemon, &result).await.0, StatusCode::OK);
    let picked = read(work).await;
    assert_eq!(picked["state"], "RECORDED", "{picked}");
    assert_eq!(
        picked["recorded"]["services"][0]["restartPolicy"]["mode"],
        mode.to_uppercase()
    );
    picked["recorded"]["version"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h179_settings_version_follows_one_installation_and_an_uncertain_rollback_withholds_it(
    pool: PgPool,
) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let first = recorded(&work, &daemon, "always").await;
    let update = recorded(&work, &daemon, "no").await;
    assert_ne!(first, update);

    let removing = work.daemons.operate(REMOVE, removal(false, false)).await;
    assert_eq!(
        removing["data"]["queueApplicationRemove"]["state"],
        "queued"
    );
    settle(&work, (&daemon, PVE_01), "application_remove").await;
    assert_eq!(read(&work).await, Value::Null);
    let reinstalled = recorded(&work, &daemon, "always").await;
    assert!(reinstalled != first && reinstalled != update);

    let rollback = work.daemons.operate(BACK, back()).await;
    assert_eq!(rollback["data"]["queueApplicationBack"]["state"], "queued");
    let item = start(&work, &daemon, &negotiated("application_back")).await;
    assert_eq!(
        read(&work).await,
        json!({"state":"RECONCILING","recorded":null})
    );
    restarted(&work, &daemon, PVE_01).await;
    assert_eq!(
        read(&work).await,
        json!({"state":"UNAVAILABLE","recorded":null})
    );
    let late = work.report(&daemon, &final_report(&item, "done")).await;
    assert_eq!(late.0, StatusCode::CONFLICT);
}
