//! Task TH190 with a throwaway PostgreSQL: a time of the schedule writes one trigger, many
//! missed times give one, a paused bot counts its skipped times, a pending time refuses the next
//! and is refused after 24 hours, a switch of the node that is off refuses the time, and K1 serves
//! `nextAt` and `upcoming` (THR-264 to THR-266, THR-277, THR-279, THR-280; OD-THR133).

pub(in crate::bots) mod pauses;

use std::sync::Arc;

use anima_hub::{
    fleet::{
        agent_threads::threads_here,
        bots::{
            model::Program,
            schedule::{Node, NodeUnreadable, Nodes, Start, Tick, Ticking, Window},
        },
    },
    ids::DeviceId,
};
use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Bots, DEVICE, PROJECT, confirm_query, input, make_query};
use crate::hub::start;

pub(super) const INSTRUCTIONS: &str = "INSTRUCTIONS-MARKER-th190-it";

const TRIGGERS: &str = "query($bot: ID!) { botTriggers(bot: $bot, first: 100) { nodes { \
    kind reference repositoryId author outcome reason } } }";

const PLANNED: &str =
    "query($id: ID!) { bot(id: $id) { state nextAt upcoming skippedWhilePaused } }";

/// The facts that the test gives for each node, and the limit windows of each account.
pub(super) struct Facts(pub(super) Node, pub(super) Vec<Window>);

#[async_trait]
impl Nodes for Facts {
    async fn node(&self, _: DeviceId, _: Start<'_>) -> Result<Node, NodeUnreadable> {
        Ok(self.0)
    }

    async fn windows(&self, _: DeviceId, _: Program) -> Result<Vec<Window>, NodeUnreadable> {
        Ok(self.1.clone())
    }
}

pub(super) const READY: Node = Node {
    up: true,
    takes_work: Some(true),
    threads_here: Some(true),
    silent_since: None,
};

pub(super) fn ticking(pool: &PgPool, bots: &Bots, node: Node) -> Ticking {
    Ticking {
        pool: pool.clone(),
        bus: bots.hub.bus.clone(),
        nodes: Arc::new(Facts(node, Vec::new())),
        started: at(-60),
    }
}

pub(super) fn at(minutes: i64) -> DateTime<Utc> {
    start() + TimeDelta::minutes(minutes)
}

/// A bot of Codex with a schedule of each hour in UTC, on the hub or on `place`.
pub(super) async fn hourly(bots: &Bots, name: &str, place: Option<Value>) -> String {
    let mut value = input(name, INSTRUCTIONS);
    value["schedule"] = json!({ "everyHours": 1, "timeZone": "UTC" });
    if let Some(place) = place {
        value["place"] = place;
    }
    let made = bots.post(&make_query(), json!({ "input": value })).await;
    made["data"]["makeBot"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no bot: {made}"))
        .to_owned()
}

pub(super) async fn confirm(bots: &Bots, id: &str) {
    let confirmed = bots
        .post(&confirm_query(), json!({ "id": id, "revision": 1 }))
        .await;
    assert!(confirmed["errors"].is_null(), "{confirmed}");
}

/// The triggers of `bot`, oldest first, without the times that the hub missed: a test that lets hours
/// pass in one round reads what the hub did with the last one.
pub(super) async fn triggers(bots: &Bots, bot: &str) -> Vec<Value> {
    let mut all = with_missed(bots, bot).await;
    all.retain(|trigger| trigger["outcome"] != "MISSED");
    all
}

/// Each trigger of `bot`, oldest first.
async fn with_missed(bots: &Bots, bot: &str) -> Vec<Value> {
    let page = bots.post(TRIGGERS, json!({ "bot": bot })).await;
    let mut nodes = page["data"]["botTriggers"]["nodes"]
        .as_array()
        .unwrap_or_else(|| panic!("no triggers: {page}"))
        .clone();
    nodes.reverse();
    nodes
}

fn time(reference: &str) -> Value {
    json!({ "kind": "SCHEDULE", "reference": reference, "repositoryId": null, "author": null })
}

fn with(mut trigger: Value, outcome: &str, reason: &str) -> Value {
    trigger["outcome"] = json!(outcome);
    trigger["reason"] = json!(reason);
    trigger
}

async fn round(ticking: &Ticking, now: DateTime<Utc>) -> Tick {
    ticking.round(now).await.expect("a round")
}

fn instants(values: &Value) -> Vec<DateTime<Utc>> {
    let list = values
        .as_array()
        .unwrap_or_else(|| panic!("no list: {values}"));
    list.iter()
        .map(|value| value.as_str().unwrap().parse().unwrap())
        .collect()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th190_a_due_time_writes_one_trigger_and_a_pending_time_waits_at_most_24_hours(
    pool: PgPool,
) {
    let bots = Bots::new(&pool).await;
    let bot = hourly(&bots, "hourly", None).await;
    confirm(&bots, &bot).await;
    let ticking = ticking(&pool, &bots, READY);

    assert_eq!(round(&ticking, at(30)).await.times, 0, "no time came");
    let missed = round(&ticking, at(200)).await;
    assert_eq!(missed.times, 1, "13:00, 14:00 and 15:00 give one time");
    assert_eq!(
        round(&ticking, at(201)).await.times,
        0,
        "a time is used once"
    );
    round(&ticking, at(245)).await;

    let waiting = with(time("2030-05-05T15:00:00Z"), "WAITING", "RUNNER_NOT_READY");
    let full = with(time("2030-05-05T16:00:00Z"), "REFUSED", "PENDING_FULL");
    assert_eq!(triggers(&bots, &bot).await, [waiting, full.clone()]);

    let day_later = round(&ticking, at(24 * 60 + 185)).await;
    assert_eq!(
        (day_later.refused, day_later.times),
        (1, 1),
        "{day_later:?}"
    );
    assert_eq!(
        triggers(&bots, &bot).await,
        [
            with(time("2030-05-05T15:00:00Z"), "REFUSED", "WAITED_TOO_LONG"),
            full,
            with(time("2030-05-06T15:00:00Z"), "WAITING", "RUNNER_NOT_READY"),
        ]
    );

    let entries: Vec<Value> = sqlx::query_scalar(
        "SELECT change FROM events.audit_log \
         WHERE change->>'action' = 'bot.trigger' AND change->>'outcome' <> 'missed' ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(entries.len(), 4, "{entries:?}");
    let first = &entries[0];
    assert_eq!(first["kind"], "schedule", "{first}");
    assert_eq!(first["outcome"], "waiting");
    assert_eq!(first["reason"], "runner_not_ready");
    assert_eq!(first.get("author"), Some(&Value::Null));
    let messages: Vec<String> = sqlx::query_scalar(
        "SELECT message FROM events.event_log WHERE message LIKE 'Bot hourly: a time of %' \
         AND message NOT LIKE '% was missed%'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(messages.len(), 4, "{messages:?}");
    let mut stored = entries.iter().map(Value::to_string).chain(messages);
    assert!(stored.all(|text| !text.contains(INSTRUCTIONS)));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th190_a_paused_bot_counts_its_skipped_times_and_plans_none(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = hourly(&bots, "sleeper", None).await;
    let paused = bots
        .post(
            "mutation($id: ID!) { pauseBot(id: $id) { state } }",
            json!({ "id": bot }),
        )
        .await;
    assert_eq!(paused["data"]["pauseBot"]["state"], "PAUSED", "{paused}");
    let ticking = ticking(&pool, &bots, READY);

    round(&ticking, at(65)).await;
    round(&ticking, at(125)).await;

    let skipped = with(time("2030-05-05T13:00:00Z"), "SKIPPED", "PAUSED");
    let again = with(time("2030-05-05T14:00:00Z"), "SKIPPED", "PAUSED");
    assert_eq!(triggers(&bots, &bot).await, [skipped, again]);
    let shown = bots.post(PLANNED, json!({ "id": bot })).await;
    let shown = &shown["data"]["bot"];
    assert_eq!(shown["skippedWhilePaused"], 2, "{shown}");
    assert_eq!(shown["nextAt"], Value::Null);
    assert_eq!(shown["upcoming"], json!([]));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th190_k1_serves_the_next_time_and_the_next_five(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let hourly = hourly(&bots, "hourly", None).await;
    let shown = bots.post(PLANNED, json!({ "id": hourly })).await;
    let upcoming = instants(&shown["data"]["bot"]["upcoming"]);
    assert_eq!(
        upcoming,
        (1..=5).map(|hour| at(hour * 60)).collect::<Vec<_>>()
    );
    assert_eq!(
        instants(&json!([shown["data"]["bot"]["nextAt"]])),
        [at(60)],
        "{shown}"
    );

    // The default input: 03:30 on Monday and Friday in Berlin. 2030-05-05 is a Sunday.
    let weekly = bots.make("weekly", INSTRUCTIONS).await["id"].clone();
    let shown = bots.post(PLANNED, json!({ "id": weekly })).await;
    let upcoming = instants(&shown["data"]["bot"]["upcoming"]);
    let first: DateTime<Utc> = "2030-05-06T01:30:00Z".parse().unwrap();
    let friday: DateTime<Utc> = "2030-05-10T01:30:00Z".parse().unwrap();
    let next_monday: DateTime<Utc> = "2030-05-13T01:30:00Z".parse().unwrap();
    assert_eq!(upcoming[..3], [first, friday, next_monday], "{shown}");
    assert_eq!(upcoming.len(), 5);

    let mut events_only = input("events-only", INSTRUCTIONS);
    events_only["schedule"] = Value::Null;
    let made = bots
        .post(&make_query(), json!({ "input": events_only }))
        .await;
    let id = &made["data"]["makeBot"]["id"];
    let shown = bots.post(PLANNED, json!({ "id": id })).await;
    let shown = &shown["data"]["bot"];
    assert_eq!(shown["upcoming"], json!([]), "{made} {shown}");
    assert_eq!(shown["nextAt"], Value::Null);
}

async fn offer(pool: &PgPool, enabled: bool) {
    sqlx::query(
        "INSERT INTO agent_threads.start_offers (device_id, account_id, pairs, enabled, expires_at) \
         VALUES ($1::uuid, gen_random_uuid(), $2, $3, now() - interval '1 day') \
         ON CONFLICT (device_id) DO UPDATE SET enabled = EXCLUDED.enabled",
    )
    .bind(DEVICE)
    .bind(json!([{ "project": PROJECT, "folder": "/srv/a", "program": "codex" }]))
    .bind(enabled)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn th190_a_switch_of_the_node_that_is_off_refuses_the_time_and_a_down_node_waits(
    pool: PgPool,
) {
    let bots = Bots::new(&pool).await;
    offer(&pool, true).await;
    let place = json!({ "deviceId": DEVICE, "folder": "/srv/a" });
    let bot = hourly(&bots, "on-node", Some(place)).await;
    confirm(&bots, &bot).await;

    let work_off = Node {
        takes_work: Some(false),
        ..READY
    };
    round(&ticking(&pool, &bots, work_off), at(65)).await;
    let down = Node { up: false, ..READY };
    round(&ticking(&pool, &bots, down), at(125)).await;

    assert_eq!(
        triggers(&bots, &bot).await,
        [
            with(time("2030-05-05T13:00:00Z"), "REFUSED", "WORK_OFF"),
            with(time("2030-05-05T14:00:00Z"), "WAITING", "NODE_DOWN"),
        ]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn th190_the_hub_reads_threads_may_start_here_from_the_last_claim(pool: PgPool) {
    let device: DeviceId = DEVICE.parse().unwrap();
    let project = PROJECT.parse().unwrap();
    let read = |folder: &'static str, program: &'static str| {
        let pool = pool.clone();
        async move {
            threads_here(&pool, device, (project, folder, program))
                .await
                .unwrap()
        }
    };
    assert_eq!(read("/srv/a", "codex").await, None, "no claim: no fact");
    offer(&pool, true).await;
    assert_eq!(
        read("/srv/a", "codex").await,
        Some(true),
        "an expired offer counts"
    );
    assert_eq!(
        read("/srv/b", "codex").await,
        Some(false),
        "a folder not in the list"
    );
    assert_eq!(
        read("/srv/a", "claude_code").await,
        Some(false),
        "another program"
    );
    assert_eq!(
        read("/srv/a", "gemini").await,
        Some(false),
        "a program K10 does not know"
    );
    offer(&pool, false).await;
    assert_eq!(
        read("/srv/a", "codex").await,
        Some(false),
        "the switch is off"
    );
}
