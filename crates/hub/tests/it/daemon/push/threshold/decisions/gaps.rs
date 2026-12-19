//! H188: the stale-evidence, mute-expiry and recovery gaps of the H125 threshold decision.
//!
//! These tests run the real K8 push, Metrics seal, Checks decision and fixture outbox of the
//! disposable Hub. The Hub clock is the injected test clock; no test waits for wall time. The
//! destinations are synthetic fixture channels, and no test reads or starts a sender.

mod mute_expiry;
mod recovery;
mod stale_evidence;

use std::ops::RangeInclusive;

use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    Clock as _, Daemons, PVE_01, configured, configured_rule, current_notice_epochs, device,
    evaluate_threshold_fixture, feed, intents, mute, push, pushing_now,
};

/// One synthetic CPU rule with two pinned fixture destinations and one unpinned channel.
struct Fixture {
    hub: Daemons,
    daemon: String,
    start: DateTime<Utc>,
    rule: Uuid,
    destinations: [Uuid; 3],
}

impl Fixture {
    async fn new(pool: &PgPool) -> Self {
        let start = pushing_now(pool)
            .await
            .duration_trunc(TimeDelta::minutes(1))
            .unwrap();
        let hub = Daemons::at(pool, start).await;
        let daemon = hub.token_for(PVE_01).await;
        let generation = configured(pool, start).await;
        let (rule, destinations) = configured_rule(pool, generation).await;
        Self {
            hub,
            daemon,
            start,
            rule,
            destinations,
        }
    }

    /// Pushes one 10-second CPU summary for each endpoint of the given whole minutes, each
    /// received at its endpoint.
    async fn minutes(&self, minutes: RangeInclusive<i64>, percent: f64) {
        self.slots(endpoints(&minutes), percent).await;
    }

    /// Pushes one summary for each given 10-second endpoint, each received at its endpoint.
    async fn slots(&self, slots: RangeInclusive<i64>, percent: f64) {
        feed(&self.hub, &self.daemon, self.start, (slots, percent)).await;
    }

    /// Pushes summaries whose endpoints are in the given minutes, all received now.
    async fn buffered(&self, minutes: RangeInclusive<i64>, percent: f64) {
        for slot in endpoints(&minutes) {
            let at = self.start + TimeDelta::seconds(slot * 10);
            push(&self.hub, &self.daemon, at, percent).await;
        }
    }

    /// Moves the Hub clock to `seconds` after the end of `minute`, then runs one decision round.
    async fn decide(&self, pool: &PgPool, (minute, seconds): (i64, i64)) -> bool {
        self.move_to(minute, seconds);
        evaluate_threshold_fixture(pool, (device(), self.rule), self.hub.clock.as_ref())
            .await
            .unwrap()
    }

    fn move_to(&self, minute: i64, seconds: i64) {
        let at = self.minute_end(minute) + TimeDelta::seconds(seconds);
        let now = self.hub.clock.now();
        assert!(at >= now, "the test clock only moves forward here");
        self.hub.clock.advance(at - now);
    }

    fn now(&self) -> DateTime<Utc> {
        self.hub.clock.now()
    }

    fn minute_end(&self, minute: i64) -> DateTime<Utc> {
        self.start + TimeDelta::minutes(minute)
    }

    /// The synthetic destination reports that it saw each intent of the rule so far.
    async fn observe(&self, pool: &PgPool, destination: usize) {
        sqlx::query(
            "UPDATE notifications.threshold_fixture_intents SET fixture_observed_at = $3
             WHERE rule_id = $1 AND channel_id = $2 AND fixture_observed_at IS NULL",
        )
        .bind(self.rule)
        .bind(self.destinations[destination])
        .bind(self.hub.clock.now())
        .execute(pool)
        .await
        .unwrap();
    }

    async fn intents(&self, pool: &PgPool, kind: &str) -> i64 {
        intents(pool, self.rule, kind).await
    }

    async fn mute_until(&self, pool: &PgPool, minute: i64) -> Uuid {
        mute(pool, self.rule, self.minute_end(minute)).await
    }

    /// Each incident of the rule, oldest first, as its closure (`None` while it is open).
    async fn incidents(&self, pool: &PgPool) -> Vec<Option<String>> {
        sqlx::query_scalar(
            "SELECT closure FROM checks.threshold_incidents
             WHERE rule_id = $1 ORDER BY opened_window_end",
        )
        .bind(self.rule)
        .fetch_all(pool)
        .await
        .unwrap()
    }

    /// The stored observation and the time of the last committed decision.
    async fn last_decision(&self, pool: &PgPool) -> (String, Option<DateTime<Utc>>) {
        sqlx::query_as("SELECT observation, collected_at FROM checks.threshold_rules WHERE id = $1")
            .bind(self.rule)
            .fetch_one(pool)
            .await
            .unwrap()
    }
}

/// The 10-second endpoints of whole minutes after the start, counted from 1.
fn endpoints(minutes: &RangeInclusive<i64>) -> RangeInclusive<i64> {
    (minutes.start() - 1) * 6 + 1..=minutes.end() * 6
}

/// The ordinary outbox and delivery log stay empty: no real channel is ever asked to send.
async fn assert_nothing_sent(pool: &PgPool) {
    let (queued, delivered): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM notifications.outbox),
                (SELECT count(*) FROM notifications.deliveries)",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!((queued, delivered), (0, 0));
}
