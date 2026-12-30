//! Task TH235 with a throwaway PostgreSQL: the times that the hub missed and their one notification
//! for each day (THR-298), and the pause of a bot whose computer was off for seven days (THR-338). The
//! pause after five failures is in `runs/nodes/pauses.rs`.

use anima_hub::fleet::bots::schedule::Node;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{READY, at, confirm, hourly, offer, ticking, time, with, with_missed};
use crate::bots::{Bots, DEVICE};

const PAUSED: &str = "query($id: ID!) { bot(id: $id) { state pauseCause pauseReason } }";
const DAY: i64 = 24 * 60;
const DOWN: Node = Node { up: false, ..READY };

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
    let down = ticking(&pool, &bots, DOWN);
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
        let node = if day == 4 { READY } else { DOWN };
        let ticking = ticking(&pool, &bots, node);
        ticking.round(at(day * DAY + 65)).await.expect("a round");
        assert_ne!(paused(&bots, &bot).await[0], "PAUSED", "day {day}");
    }
}
