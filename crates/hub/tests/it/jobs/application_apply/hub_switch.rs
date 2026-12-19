//! The Hub's own work switch, **Takes work** (USE-004). While it is off, the Hub gives the machine
//! no container item other than `container_action` with `stop` (K10 Section 7).
use super::{Actor, PVE_01, PgPool, StatusCode, Value, Work, enqueue, hosting, jobs::State, json};

/// The operator sets the Hub switch of the machine, as the **Work** card does.
async fn switch(work: &Work, on: bool) {
    let answer = work
        .daemons
        .operate(
            "mutation($id: ID!, $on: Boolean!) { setDeviceWork(deviceId: $id, on: $on) }",
            json!({ "id": PVE_01, "on": on }),
        )
        .await;
    assert_eq!(answer["data"]["setDeviceWork"], true, "{answer}");
}

/// The operator asks for the stop of one container on the machine; the ID of the queued item.
async fn queue_stop(work: &Work) -> Value {
    let input = json!({"input":{"deviceId":PVE_01,"containerId":"b".repeat(64),"action":"STOP"}});
    let answer = work
        .daemons
        .operate(
            "mutation($input: ContainerActionInput!) { queueContainerAction(input: $input) { id state } }",
            input,
        )
        .await;
    let queued = &answer["data"]["queueContainerAction"];
    assert_eq!(queued["state"], "queued", "{answer}");
    queued["id"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h225_a_container_stop_still_goes_while_the_hub_switch_is_off(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let apply = enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    switch(&work, false).await;
    let stop = queue_stop(&work).await;

    let (status, item) = work.claim(&daemon, &hosting(PVE_01, &json!([]))).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["id"], stop);
    assert_eq!(item["type"], "container_action");
    assert_eq!(item["parameters"]["action"], "stop");
    let holds = json!([{"id":item["id"],"attempt":item["attempt"]}]);
    assert_eq!(
        work.claim(&daemon, &hosting(PVE_01, &holds)).await.0,
        StatusCode::NO_CONTENT,
        "the Hub switch holds the apply"
    );
    assert_eq!(work.job(apply.id).await.0.state, State::Queued);

    switch(&work, true).await;
    let (_, item) = work.claim(&daemon, &hosting(PVE_01, &holds)).await;
    assert_eq!(item["id"], apply.id.to_string(), "{item}");
}
