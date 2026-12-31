//! A minute window read as minute edges and whole hours gives the sums of the minute rows (CHK-011).

use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    fleet::checks::{
        Beat, CheckState,
        probe::{Failure, ProbeResult},
        store,
        uptime::{Resolution, Tally},
    },
    ids::{CheckId, DeviceId},
    status::Status::{self, Degraded, Down, Up},
};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";

fn device() -> DeviceId {
    DEVICE.parse().unwrap()
}

fn hours(count: i64) -> TimeDelta {
    TimeDelta::hours(count)
}

fn minutes(count: i64) -> TimeDelta {
    TimeDelta::minutes(count)
}

/// One check with a beat every 7 minutes from three hours ago to now, the last one at `now`.
async fn check_with_beats(pool: &PgPool, now: DateTime<Utc>) -> Vec<(DateTime<Utc>, Status)> {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO checks.checks (id, device_id, type, name) VALUES ($1, $2::uuid, 'icmp', 'Ping')")
        .bind(id)
        .bind(DEVICE)
        .execute(pool)
        .await
        .unwrap();
    let top = now.duration_trunc(hours(1)).unwrap();
    let mut times: Vec<_> = (0..180_i64)
        .map(|n| top - hours(3) + minutes(7 * n))
        .take_while(|at| *at < now)
        .collect();
    times.push(now);
    let mut conn = pool.acquire().await.unwrap();
    let mut written = Vec::new();
    for (n, at) in times.into_iter().enumerate() {
        let status = [Up, Down, Degraded][n % 3];
        let probe = if status == Down {
            ProbeResult::failed(&Failure::NoReply)
        } else {
            ProbeResult::up(std::time::Duration::from_millis(3))
        };
        let state = CheckState {
            status,
            failures: 0,
            next_due_at: None,
        };
        let beat = Beat::of(probe, (state, status), at);
        let _ = store::record_beat(&mut conn, id.into(), &beat)
            .await
            .unwrap();
        written.push((at, status));
    }
    written
}

fn counted(
    beats: &[(DateTime<Utc>, Status)],
    (start, end): (DateTime<Utc>, DateTime<Utc>),
) -> Tally {
    let in_window = |status| {
        let count = beats
            .iter()
            .filter(|(at, kind)| (start..end).contains(at) && *kind == status);
        i64::try_from(count.count()).unwrap()
    };
    Tally {
        up: in_window(Up),
        down: in_window(Down),
        degraded: in_window(Degraded),
    }
}

/// The sum of the device, which is the sum of its only check.
async fn read(pool: &PgPool, window: (DateTime<Utc>, DateTime<Utc>)) -> Tally {
    let rows = store::tallies(pool, &[device()], Resolution::Minute, window)
        .await
        .unwrap();
    let of_device = rows.first().map_or_default(|(_, tally)| *tally);
    let checks: Vec<CheckId> =
        sqlx::query_scalar("SELECT id FROM checks.checks WHERE device_id = $1::uuid")
            .bind(DEVICE)
            .fetch_all(pool)
            .await
            .unwrap();
    let rows = store::check_tallies(pool, &checks, Resolution::Minute, window)
        .await
        .unwrap();
    let of_check = rows.first().map_or_default(|(_, tally)| *tally);
    assert_eq!((checks.len(), of_check), (1, of_device));
    of_device
}

async fn now_of(pool: &PgPool) -> DateTime<Utc> {
    sqlx::query_scalar("SELECT pg_catalog.now()")
        .fetch_one(pool)
        .await
        .unwrap()
}

macro_rules! uptime_test {
    ($(async fn $name:ident($pool:ident: PgPool) $body:block)*) => {
        $(#[sqlx::test(
            migrator = "crate::MIGRATIONS",
            fixtures(path = "../../../../tests/fixtures", scripts("devices"))
        )]
        async fn $name($pool: PgPool) $body)*
    };
}

uptime_test! {
    async fn chk_011_a_window_starting_on_an_hour_sums_as_the_minute_rows(pool: PgPool) {
        let now = now_of(&pool).await;
        let beats = check_with_beats(&pool, now).await;
        let top = now.duration_trunc(hours(1)).unwrap();
        let window = (top - hours(2), top);
        assert_ne!(counted(&beats, window), Tally::default());
        assert_eq!(read(&pool, window).await, counted(&beats, window));
    }

    async fn chk_011_a_window_with_no_whole_hour_sums_as_the_minute_rows(pool: PgPool) {
        let now = now_of(&pool).await;
        let beats = check_with_beats(&pool, now).await;
        let top = now.duration_trunc(hours(1)).unwrap();
        let window = (top - hours(2) + minutes(10), top - hours(2) + minutes(50));
        assert_ne!(counted(&beats, window), Tally::default());
        assert_eq!(read(&pool, window).await, counted(&beats, window));
    }

    async fn chk_011_a_window_with_a_beat_in_the_current_hour_sums_as_the_minute_rows(pool: PgPool) {
        let now = now_of(&pool).await;
        let beats = check_with_beats(&pool, now).await;
        let top = now.duration_trunc(hours(1)).unwrap();
        let window = (top - hours(2) + minutes(10), now + TimeDelta::seconds(1));
        assert_eq!(read(&pool, window).await, counted(&beats, window));
    }

    async fn chk_011_an_hour_row_that_drifts_from_its_minute_rows_changes_the_sum(pool: PgPool) {
        let now = now_of(&pool).await;
        let beats = check_with_beats(&pool, now).await;
        let top = now.duration_trunc(hours(1)).unwrap();
        let window = (top - hours(2) + minutes(10), top);
        sqlx::query("UPDATE checks.uptime_hour SET up_count = up_count + 5 WHERE bucket = $1")
            .bind(top - hours(1))
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(read(&pool, window).await.up, counted(&beats, window).up + 5);
    }
}
