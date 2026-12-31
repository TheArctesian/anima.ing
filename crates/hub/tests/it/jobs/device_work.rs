//! `Device.work` (USE-004, ROU-006, R-756): the client reads the switch at the machine,
//! the switch in the hub and the exclusion apart from each other.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{PVE_01, Work, claim_of};

const WORK: &str = "query($id: ID!) { device(id: $id) {
    work { onAtMachine onInHub heldOffUntil excluded } } }";

async fn work_of(work: &Work) -> Value {
    let answer = work.daemons.operate(WORK, json!({ "id": PVE_01 })).await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["device"]["work"].clone()
}

/// A claim with `switch` at the machine; the hub answers `answer` and records the switch either way.
async fn claim(work: &Work, token: &str, switch: &str, answer: StatusCode) {
    let mut body = claim_of(PVE_01, &json!([]));
    body["switch"] = json!(switch);
    let (status, refusal) = work.claim(token, &body).await;
    assert_eq!(status, answer, "{refusal}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn use_004_the_work_state_keeps_the_machine_and_the_hub_apart(pool: PgPool) {
    let work = Work::new(&pool).await;
    assert_eq!(
        work_of(&work).await,
        Value::Null,
        "a machine that never asked"
    );

    let token = work.daemons.token_for(PVE_01).await;
    claim(&work, &token, "off", StatusCode::NO_CONTENT).await;
    assert_eq!(
        work_of(&work).await,
        json!({ "onAtMachine": false, "onInHub": true, "heldOffUntil": null, "excluded": false })
    );

    let off = work
        .daemons
        .operate(
            "mutation($id: ID!) { setDeviceWork(deviceId: $id, on: false) }",
            json!({ "id": PVE_01 }),
        )
        .await;
    assert_eq!(off["data"]["setDeviceWork"], true, "{off}");
    let excluded = work
        .daemons
        .operate(
            "mutation($id: ID!) { setDeviceWorkExcluded(deviceId: $id, excluded: true) }",
            json!({ "id": PVE_01 }),
        )
        .await;
    assert_eq!(
        excluded["data"]["setDeviceWorkExcluded"], true,
        "{excluded}"
    );

    claim(&work, &token, "on", StatusCode::FORBIDDEN).await;
    assert_eq!(
        work_of(&work).await,
        json!({ "onAtMachine": true, "onInHub": false, "heldOffUntil": null, "excluded": true })
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mac_test_builders_preserve_exclusions_across_consent_changes(pool: PgPool) {
    let work = Work::new(&pool).await;
    let _token = work.daemons.token_for(PVE_01).await;
    let query = "{ macTestBuilders { enabled excluded } }";
    let initial = work.daemons.operate(query, json!({})).await;
    assert_eq!(
        initial["data"]["macTestBuilders"],
        json!({"enabled":false,"excluded":[]}),
        "{initial}"
    );
    for (enabled, device) in [
        (true, None),
        (false, Some(PVE_01)),
        (false, None),
        (true, None),
    ] {
        let result = work
            .daemons
            .operate(
                "mutation($id:ID,$on:Boolean!){setMacTestBuilders(deviceId:$id,enabled:$on)}",
                json!({"id":device,"on":enabled}),
            )
            .await;
        assert_eq!(result["data"]["setMacTestBuilders"], true, "{result}");
    }
    let final_state = work.daemons.operate(query, json!({})).await;
    assert_eq!(
        final_state["data"]["macTestBuilders"],
        json!({"enabled":true,"excluded":[PVE_01]})
    );
    assert_eq!(work_of(&work).await, Value::Null);
}
