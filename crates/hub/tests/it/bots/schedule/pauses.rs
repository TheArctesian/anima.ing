//! Task TH235 with a throwaway PostgreSQL: the times that the hub missed and their one notification
//! for each day (THR-298), and the pause of a bot whose computer was off for seven days (THR-338). The
//! pause after five failures is in `runs/nodes/pauses.rs`.

use anima_hub::fleet::bots::schedule::Node;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{INSTRUCTIONS, READY, at, confirm, hourly, offer, ticking, time, with, with_missed};
use crate::bots::{Bots, DEVICE, input, make_query};

const PAUSED: &str = "query($id: ID!) { bot(id: $id) { state pauseCause pauseReason } }";
const DAY: i64 = 24 * 60;

/// A node that does not report since this minute.
fn silent(since: i64) -> Node {
    Node {
        up: false,
        silent_since: Some(at(since)),
        ..READY
    }
}

/// A channel that takes each notice of the hub.
pub(in crate::bots) async fn channel(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO notifications.channels (id, name, kind, on_by_default) \
         VALUES (gen_random_uuid(), 'ops', 'webhook', true)",
    )
    .execute(pool)
    .await
    .unwrap();
}

/// The queued notices of `kind`, in the order of their title.
pub(in crate::bots) async fn notices(pool: &PgPool, kind: &str) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT payload FROM notifications.outbox WHERE kind = $1 ORDER BY payload ->> 'title'",
    )
    .bind(kind)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// `state`, `pauseCause` and `pauseReason` of `bot`.
pub(in crate::bots) async fn paused(bots: &Bots, bot: &str) -> [Value; 3] {
    let read = bots.post(PAUSED, json!({ "id": bot })).await;
    let bot = &read["data"]["bot"];
    ["state", "pauseCause", "pauseReason"].map(|field| bot[field].clone())
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_298_a_hub_that_was_off_for_three_days_tells_each_day_once_and_makes_one_run(
    pool: PgPool,
) {
    let bots = Bots::new(&pool).await;
    channel(&pool).await;
    let bot = hourly(&bots, "hourly", None).await;
    confirm(&bots, &bot).await;
    let ticking = ticking(&pool, &bots, READY);
    ticking.round(at(65)).await.expect("on time");
    assert_eq!(notices(&pool, "bot_missed").await, Vec::<Value>::new());

    let back = ticking.round(at(3 * DAY + 30)).await.expect("a round");
    assert_eq!(
        (back.times, back.missed),
        (1, 70),
        "14:00 to 11:00, then 12:00"
    );

    let shown = with_missed(&bots, &bot).await;
    let of = |outcome: &str| shown.iter().filter(|one| one["outcome"] == outcome).count();
    assert_eq!((of("MISSED"), of("REFUSED"), of("WAITING")), (70, 1, 1));
    let first = with(time("2030-05-05T14:00:00Z"), "MISSED", "NOT_HANDLED");
    assert!(shown.contains(&first), "{shown:?}");
    let told = notices(&pool, "bot_missed").await;
    let titles: Vec<&str> = told
        .iter()
        .filter_map(|one| one["title"].as_str())
        .collect();
    assert_eq!(
        titles,
        [
            "10 planned runs were missed on 2030-05-05",
            "13 planned runs were missed on 2030-05-08",
            "24 planned runs were missed on 2030-05-06",
            "24 planned runs were missed on 2030-05-07",
        ]
    );
    assert!(told[0]["body"].as_str().unwrap().contains("Bots: hourly."));

    ticking.round(at(3 * DAY + 31)).await.expect("a round");
    ticking.round(at(3 * DAY + 140)).await.expect("late again");
    assert_eq!(
        notices(&pool, "bot_missed").await.len(),
        4,
        "a day is told once"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_298_a_time_within_15_minutes_and_the_times_of_a_paused_bot_are_not_missed(
    pool: PgPool,
) {
    let bots = Bots::new(&pool).await;
    channel(&pool).await;
    let bot = hourly(&bots, "hourly", None).await;
    confirm(&bots, &bot).await;
    let ticking = ticking(&pool, &bots, READY);
    assert_eq!(ticking.round(at(75)).await.expect("a round").missed, 0);
    bots.post(
        "mutation($id: ID!) { pauseBot(id: $id) { state } }",
        json!({ "id": bot }),
    )
    .await;
    let later = ticking.round(at(DAY)).await.expect("a round");
    assert_eq!((later.times, later.missed), (1, 0), "{later:?}");
    assert_eq!(notices(&pool, "bot_missed").await, Vec::<Value>::new());
}

/// A confirmed bot of each hour on `pve-01`.
async fn on_the_node(pool: &PgPool, bots: &Bots) -> String {
    channel(pool).await;
    offer(pool, true).await;
    let place = json!({ "deviceId": DEVICE, "folder": "/srv/a" });
    let bot = hourly(bots, "on-node", Some(place)).await;
    confirm(bots, &bot).await;
    bot
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_338_a_computer_that_was_off_for_seven_days_pauses_its_bot_once(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = on_the_node(&pool, &bots).await;
    let down = ticking(&pool, &bots, silent(0));
    for day in 0..7 {
        down.round(at(day * DAY + 65)).await.expect("a round");
        assert_ne!(paused(&bots, &bot).await[0], "PAUSED", "day {day}");
    }
    down.round(at(7 * DAY + 65)).await.expect("a round");
    let by_the_hub = [json!("PAUSED"), json!("COMPUTER_OFF"), Value::Null];
    assert_eq!(paused(&bots, &bot).await, by_the_hub);
    for day in 8..10 {
        down.round(at(day * DAY + 65)).await.expect("a round");
    }
    let told = notices(&pool, "bot_paused").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["title"], "Bot on-node is paused");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_338_a_computer_that_was_on_for_a_day_starts_the_seven_days_again(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = on_the_node(&pool, &bots).await;
    for day in 0..9 {
        let node = match day {
            0..4 => silent(0),
            4 => READY,
            _ => silent(5 * DAY),
        };
        let ticking = ticking(&pool, &bots, node);
        ticking.round(at(day * DAY + 65)).await.expect("a round");
        assert_ne!(paused(&bots, &bot).await[0], "PAUSED", "day {day}");
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_338_a_hub_that_was_off_blames_no_computer_and_keeps_its_missed_times(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = on_the_node(&pool, &bots).await;
    let waits = ticking(&pool, &bots, silent(0));
    waits.round(at(65)).await.expect("a round");

    // The hub marked each daemon as silent when it came back.
    let mut back = ticking(&pool, &bots, silent(8 * DAY));
    back.started = at(8 * DAY);
    let first = back.round(at(8 * DAY + 1)).await.expect("a round");
    assert_eq!((first.times, first.refused), (1, 1));
    assert!(first.missed > 100, "{first:?}");
    back.round(at(8 * DAY + 65)).await.expect("a round");
    assert_ne!(paused(&bots, &bot).await[0], "PAUSED");
    assert_eq!(
        notices(&pool, "bot_missed").await.len(),
        9,
        "one for each day"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_338_a_hub_that_just_started_gives_the_computer_time_to_report(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = on_the_node(&pool, &bots).await;
    let waits = ticking(&pool, &bots, silent(0));
    waits.round(at(65)).await.expect("a round");
    waits.round(at(DAY + 65)).await.expect("a round");

    let mut back = ticking(&pool, &bots, silent(0));
    back.started = at(8 * DAY);
    back.round(at(8 * DAY + 1)).await.expect("a round");
    assert_ne!(paused(&bots, &bot).await[0], "PAUSED");
    back.round(at(8 * DAY + 16)).await.expect("a round");
    assert_eq!(paused(&bots, &bot).await[1], "COMPUTER_OFF");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_298_a_pause_of_the_hub_does_not_hide_the_times_that_came_before_it(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    channel(&pool).await;
    let bot = hourly(&bots, "hourly", None).await;
    confirm(&bots, &bot).await;
    let ticking = ticking(&pool, &bots, READY);
    ticking.round(at(65)).await.expect("on time");
    sqlx::query(
        "UPDATE bots.bots SET paused = true, pause_cause = 'failures', \
         pause_reason = 'not_followed', pause_at = $1",
    )
    .bind(at(5 * 60 + 30))
    .execute(&pool)
    .await
    .unwrap();
    let back = ticking.round(at(8 * 60 + 5)).await.expect("a round");
    assert_eq!((back.times, back.missed), (1, 4), "14:00 to 17:00");
    assert_eq!(notices(&pool, "bot_missed").await.len(), 1);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_338_a_resume_starts_the_seven_days_again_while_the_computer_is_off(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = on_the_node(&pool, &bots).await;
    let down = ticking(&pool, &bots, silent(0));
    for day in 0..8 {
        down.round(at(day * DAY + 65)).await.expect("a round");
    }
    assert_eq!(paused(&bots, &bot).await[1], "COMPUTER_OFF");
    bots.post(
        "mutation($id: ID!) { resumeBot(id: $id) { state } }",
        json!({ "id": bot }),
    )
    .await;
    // The clock of the hub of the test stands still.
    sqlx::query("UPDATE bots.bots SET failures_from = $1, changed_at = $1")
        .bind(at(7 * DAY + 70))
        .execute(&pool)
        .await
        .unwrap();
    for day in 7..14 {
        down.round(at(day * DAY + 130)).await.expect("a round");
        assert_ne!(paused(&bots, &bot).await[0], "PAUSED", "day {day}");
    }
    down.round(at(14 * DAY + 130)).await.expect("a round");
    assert_eq!(paused(&bots, &bot).await[1], "COMPUTER_OFF");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn thr_338_a_bot_with_no_schedule_pauses_too(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    offer(&pool, true).await;
    let mut value = input("events", INSTRUCTIONS);
    value["schedule"] = Value::Null;
    value["place"] = json!({ "deviceId": DEVICE, "folder": "/srv/a" });
    let made = bots.post(&make_query(), json!({ "input": value })).await;
    let bot = made["data"]["makeBot"]["id"].as_str().expect("a bot");
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, at, outcome, reason) \
         VALUES (gen_random_uuid(), $1::uuid, 'mention', '#1', $2, 'refused', 'waited_too_long')",
    )
    .bind(bot)
    .bind(at(10))
    .execute(&pool)
    .await
    .unwrap();
    let down = ticking(&pool, &bots, silent(0));
    down.round(at(6 * DAY)).await.expect("a round");
    assert_ne!(paused(&bots, bot).await[0], "PAUSED");
    down.round(at(7 * DAY)).await.expect("a round");
    assert_eq!(paused(&bots, bot).await[1], "COMPUTER_OFF");
}
