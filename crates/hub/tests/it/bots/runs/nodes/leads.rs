//! The wake of the lead of a workstream, and its run on a computer (WKS-012, WKS-044 to WKS-050).

mod computers;
mod messages;
mod stops;

use std::sync::Arc;

use anima_hub::{
    clock::FixedClock,
    fleet::bots::{
        runs::{Forge, Running, Starter},
        schedule::Nodes,
    },
    ids::RepositoryId,
    work::workstreams::{
        lead::{
            pulls::{Pulls, Unread},
            waking::Waking,
        },
        model::Seen,
    },
};
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

pub(in crate::bots::runs) use self::computers::NoLeads;
use self::computers::Outdated;
use super::{
    DEVICE, FOLDER, NEXT_RUNNER, Node, RUNNER, Thread, confirm, message, prompt, tick, turn_ended,
};
use crate::{
    bots::{
        PROJECT, add_account, change_query, input,
        runs::{READY, Scene, triggers},
        schedule::{Facts, hourly},
    },
    daemon::harness::{Daemons, pushing_now},
    hub::{start, test_vault},
};

struct NoPulls;

#[async_trait::async_trait]
impl Pulls for NoPulls {
    async fn now(&self, _: RepositoryId, _: i32) -> Result<Option<Seen>, Unread> {
        Err(Unread)
    }
}

struct Desk {
    scene: Scene,
    node: Node,
    pool: PgPool,
    bot: String,
    workstream: Value,
}

impl Desk {
    /// A bot that leads an active workstream, on the computer or on the hub.
    async fn new(pool: &PgPool, on_node: bool) -> Self {
        Self::with(pool, on_node, Arc::new(Facts(READY, Vec::new()))).await
    }

    async fn with(pool: &PgPool, on_node: bool, nodes: Arc<dyn Nodes>) -> Self {
        let hub = Daemons::served(pool, pushing_now(pool).await).await;
        let mut scene = Scene::new(pool).await;
        scene.starter = Starter::new(Running {
            arrivals: anima_hub::fleet::agent_threads::Arrivals::default(),
            pool: pool.clone(),
            bus: scene.bots.hub.bus.clone(),
            link: scene.link.clone(),
            vault: test_vault(),
            forge: Arc::clone(&scene.github) as Arc<dyn Forge>,
            nodes,
            leads: Arc::new(waking(&scene, pool)),
            clock: Arc::new(FixedClock(start())),
            random: || Some([9; 16]),
        });
        let node = Node::on(hub).await;
        let place = on_node.then(|| json!({"deviceId": DEVICE, "folder": FOLDER}));
        let bot = hourly(&scene.bots, "hourly", place).await;
        confirm(&scene.bots, &bot).await;
        let made = scene.bots.post(
            "mutation($input: WorkstreamInput!) { makeWorkstream(input: $input) { id } }",
            json!({"input": { "name": "Billing", "level": "WORK", "projectIds": [PROJECT],
                "brief": { "purpose": "Move the invoices." }, "leadBotId": bot }}),
        );
        let workstream = made.await["data"]["makeWorkstream"]["id"].clone();
        assert!(workstream.is_string());
        Self {
            scene,
            node,
            pool: pool.clone(),
            bot,
            workstream,
        }
    }

    async fn wakes(&self, minute: i64) -> usize {
        let waking = waking(&self.scene, &self.pool);
        waking.round(&NoPulls, super::at(minute)).await.unwrap()
    }

    async fn tell(&self, text: &str) -> Value {
        let query = "mutation($of: ID!, $request: ID!, $text: String!) { \
            tellWorkstreamLead(workstream: $of, request: $request, text: $text) { id } }";
        let variables = json!({"of": self.workstream, "request": Uuid::now_v7(), "text": text});
        self.scene.bots.post(query, variables).await
    }

    /// The computer takes the active run as `runner`, whose turn then ends.
    async fn ran(&self, runner: &'static str) -> Thread {
        let run = self.scene.active_run(&self.bot).await;
        let mut thread = self.node.takes(run.as_str().expect("a run"), runner).await;
        let turn = [prompt(), message("Done."), turn_ended("completed")];
        self.node.says(&mut thread, "idle", &turn).await;
        thread
    }

    async fn last(&self) -> (Value, Value, Value) {
        let all = triggers(&self.scene.bots, &self.bot).await;
        let last = all.last().expect("a trigger");
        let part = |name: &str| last[name].clone();
        (part("kind"), part("outcome"), part("reason"))
    }

    /// The facts of the prompt of the active run.
    async fn told(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT facts FROM workstreams.lead_runs ORDER BY started_at DESC, run DESC LIMIT 1",
        )
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }
}

fn waking(scene: &Scene, pool: &PgPool) -> Waking {
    Waking {
        db: pool.clone(),
        bus: scene.bots.hub.bus.clone(),
        clock: Arc::new(FixedClock(start())),
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn wks_046_a_new_fact_makes_one_run_with_the_tools_of_the_lead(pool: PgPool) {
    const TEXT: &str = "Start with the oldest invoice.";
    let led = Desk::new(&pool, true).await;
    assert_eq!(led.wakes(1).await, 1, "the brief is new");
    assert_eq!(led.wakes(2).await, 0, "its trigger waits");
    assert_eq!(led.scene.round(3).await.started, 1);
    assert_eq!(led.wakes(4).await, 0, "its run is active");
    led.ran(RUNNER).await;
    assert_eq!(led.scene.round(5).await.ended, 1);
    assert_eq!(led.wakes(6).await, 0, "the lead knows it");

    let told = led.tell(TEXT).await;
    assert!(told["errors"].is_null(), "{told}");
    assert_eq!(led.wakes(5).await, 0, "too soon after the last wake");
    assert_eq!(led.wakes(7).await, 1);
    assert_eq!(led.scene.round(8).await.started, 1);
    assert!(
        led.told()
            .await
            .iter()
            .any(|fact| fact.starts_with("message:"))
    );
    let thread = led.ran(NEXT_RUNNER).await;
    assert_eq!(thread.tools, "workstream");
    let given = thread.prompt.to_string();
    assert!(given.contains(TEXT), "{given}");
    let audited: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM events.audit_log AS entry WHERE entry::text LIKE '%' || $1 || '%'",
    )
    .bind(TEXT)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audited, 0, "the audit log has no text of a message");
    let kept: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workstreams.messages WHERE given_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(kept, 0, "the message is given one time");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn wks_047_a_time_with_no_new_fact_is_skipped(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    tick(&led.scene, &pool, 60).await;
    assert_eq!(led.scene.round(61).await.started, 1, "the brief is new");
    led.ran(NEXT_RUNNER).await;
    assert_eq!(led.scene.round(62).await.ended, 1);
    tick(&led.scene, &pool, 120).await;
    assert_eq!(led.scene.round(121).await.started, 0);
    let skipped = (
        json!("SCHEDULE"),
        json!("SKIPPED"),
        json!("NOTHING_CHANGED"),
    );
    assert_eq!(led.last().await, skipped);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn wks_049_a_lead_on_the_hub_is_refused_one_time_with_its_reason(pool: PgPool) {
    let led = Desk::new(&pool, false).await;
    led.wakes(1).await;
    let refused = (
        json!("WORKSTREAM"),
        json!("REFUSED"),
        json!("LEAD_NEEDS_COMPUTER"),
    );
    assert_eq!(led.last().await, refused);
    led.wakes(2).await;
    assert_eq!(triggers(&led.scene.bots, &led.bot).await.len(), 1);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn wks_049_a_lead_that_names_an_account_of_the_hub_is_refused_with_its_reason(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let mut definition = input("hourly", "Lead the work.");
    definition["anyDevice"] = json!(true);
    definition["account"] = json!(add_account(&pool, "Work", b"{}").await);
    let bots = &led.scene.bots;
    let asked = json!({ "id": led.bot, "revision": 1, "input": definition });
    let changed = bots.post(&change_query(), asked).await;
    assert!(changed["errors"].is_null(), "{changed}");
    led.wakes(1).await;
    assert_eq!(led.last().await.2, "LEAD_NEEDS_COMPUTER");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn wks_050_a_launch_whose_workstream_is_gone_never_starts(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    led.wakes(1).await;
    assert_eq!(led.scene.round(2).await.started, 1);
    let delete = "mutation($id: ID!) { deleteWorkstream(id: $id, confirm: \"Billing\") }";
    let deleted = led
        .scene
        .bots
        .post(delete, json!({ "id": led.workstream }))
        .await;
    assert!(deleted["errors"].is_null(), "{deleted}");
    let (status, item) = led.node.claim().await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{item}");
    assert_eq!(led.scene.round(3).await.ended, 1, "and its run ends");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn wks_049_a_computer_that_is_too_old_starts_no_lead_and_says_so(pool: PgPool) {
    let led = Desk::with(&pool, true, Arc::new(Outdated)).await;
    led.wakes(1).await;
    assert_eq!(led.scene.round(2).await.started, 0);
    let waits = (
        json!("WORKSTREAM"),
        json!("WAITING"),
        json!("COMPUTER_OUTDATED"),
    );
    assert_eq!(led.last().await, waits);
    assert_eq!(led.node.claim().await.0, StatusCode::NO_CONTENT);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn wks_046_a_paused_bot_keeps_its_facts_for_later(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    let pause = |paused| {
        sqlx::query("UPDATE bots.bots SET paused = $1")
            .bind(paused)
            .execute(&pool)
    };
    pause(true).await.unwrap();
    assert_eq!(led.wakes(1).await, 0);
    pause(false).await.unwrap();
    assert_eq!(led.wakes(2).await, 1);
}
