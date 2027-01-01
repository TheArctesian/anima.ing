//! Task TH221 (THR-291): a bot on any device. `makeBot` keeps "any device" and refuses it with a
//! place; a round starts a waiting time on the machine that the hub picks (here the runner of the
//! hub, as no node offers a folder) and keeps when the bot last ran there; with no machine that
//! can take the run, the waiting time says `NO_MACHINE`.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{INSTRUCTIONS, READY, Scene, at, confirm, started, ticking, triggers};
use crate::bots::{DEVICE, add_account, input, make_query};

const PLACE: &str = "query($id: ID!) { bot(id: $id) { place { anyDevice deviceId folder } } }";

/// A bot of `program` on any device with a schedule of each hour in UTC.
async fn anywhere(scene: &Scene, name: &str, program: &str) -> String {
    let mut value = input(name, INSTRUCTIONS);
    value["program"] = json!(program);
    value["anyDevice"] = json!(true);
    value["schedule"] = json!({ "everyHours": 1, "timeZone": "UTC" });
    let made = scene
        .bots
        .post(&make_query(), json!({ "input": value }))
        .await;
    made["data"]["makeBot"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no bot: {made}"))
        .to_owned()
}

/// The waiting times of `bot` after a tick of the schedule.
async fn waiting(scene: &Scene, pool: &PgPool, bot: &str) -> Vec<Value> {
    confirm(&scene.bots, bot).await;
    ticking(pool, &scene.bots, READY)
        .round(at(200))
        .await
        .expect("a tick");
    triggers(&scene.bots, bot).await
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_291_a_bot_keeps_any_device_and_refuses_it_with_a_place(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let bot = anywhere(&scene, "anywhere", "codex").await;
    let read = scene.bots.post(PLACE, json!({ "id": bot })).await;
    assert_eq!(
        read["data"]["bot"]["place"],
        json!({ "anyDevice": true, "deviceId": null, "folder": null }),
        "{read}"
    );

    let mut both = input("both", INSTRUCTIONS);
    both["anyDevice"] = json!(true);
    both["place"] = json!({ "deviceId": DEVICE, "folder": "/srv/a" });
    let refused = scene
        .bots
        .post(&make_query(), json!({ "input": both }))
        .await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "VALIDATION",
        "{refused}"
    );
    let fields = refused["errors"][0]["extensions"]["fields"]
        .as_array()
        .unwrap();
    assert_eq!(fields.len(), 1, "{refused}");
    assert_eq!(fields[0]["field"], "anyDevice");
    assert!(!refused.to_string().contains(INSTRUCTIONS));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_291_a_waiting_time_runs_on_the_picked_machine_and_the_hub_keeps_when(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = anywhere(&scene, "anywhere", "codex").await;
    assert_eq!(waiting(&scene, &pool, &bot).await[0]["outcome"], "WAITING");

    assert_eq!(scene.round(201).await.started, 1);
    let start = started(&mut scene).await;
    assert_eq!(scene.active_run(&bot).await, json!(start.run.to_string()));
    let ran_on: Vec<Option<uuid::Uuid>> =
        sqlx::query_scalar("SELECT device_id FROM bots.machine_runs WHERE bot_id = $1::uuid")
            .bind(&bot)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        ran_on,
        [None],
        "the run went to the hub, and the hub keeps it"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_291_with_no_machine_the_time_waits_with_no_machine(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let bot = anywhere(&scene, "nowhere", "claude_code").await;
    assert_eq!(waiting(&scene, &pool, &bot).await[0]["outcome"], "WAITING");

    assert_eq!(scene.round(201).await.started, 0);
    let shown = triggers(&scene.bots, &bot).await;
    assert_eq!(
        (&shown[0]["outcome"], &shown[0]["reason"]),
        (&json!("WAITING"), &json!("NO_MACHINE")),
        "{shown:?}"
    );
    assert!(scene.active_run(&bot).await.is_null());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_342_a_bot_on_any_device_never_leaves_the_account_that_it_names(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let work = add_account(&pool, "Work", b"{}").await;
    let mut value = input("named", INSTRUCTIONS);
    value["anyDevice"] = json!(true);
    value["account"] = json!(work);
    let made = scene
        .bots
        .post(&make_query(), json!({ "input": value }))
        .await;
    let bot = made["data"]["makeBot"]["id"].as_str().unwrap().to_owned();
    confirm(&scene.bots, &bot).await;
    sqlx::query(
        "UPDATE bots.agent_accounts SET state = 'needs_sign_in', failure = 'refused' \
         WHERE label = 'Work'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let read = scene
        .bots
        .post(
            "query($id: ID!) { bot(id: $id) { state reason } }",
            json!({ "id": bot }),
        )
        .await;
    assert_eq!(
        read["data"]["bot"],
        json!({ "state": "BROKEN", "reason": "HUB_SIGN_IN_MISSING" }),
        "it waits for its account: {read}"
    );
}
