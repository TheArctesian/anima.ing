//! The regression tests of the U11 security review of the hub side of the rollouts: the file
//! turns and the slow-rate end (F1), the previous version that a device claims (F2), a machine
//! that gets its file and the first step that no machine proved (F3), the audit entry of an
//! automatic start (F4), the lock of the folder of kept releases (F5), and a step mark that a pause
//! came before (F6). The tests of F4 and F6 need PostgreSQL.

use std::{path::PathBuf, time::Duration};

use chrono::Utc;
use daemon_core::wire::{BatchUpdate, UpdateRequest};
use serde_json::json;
use sqlx::PgPool;

use super::{NEW, OLD, at, device, machine, release, updated, version, with_said};
use crate::{
    fleet::{
        events::Bus,
        rollout::{
            Aim, Next, Pace, Reach, Rollout, Step, instruction, next,
            release::{
                FILE_TURN_WAIT, FileTurns, Kept, RATE_GRACE, SLOWEST_BYTES_PER_SECOND, Shelf,
                served, start_sending, too_slow,
            },
            running::advance::{Tick, advance},
            store::{self, Arrival, Begun, Held, Mark, Opening, StepMark},
        },
    },
    ids::DeviceId,
};

// F1 (K8 Section 8.3, ROL-027): a third file request waits for a turn, and a slow file loses its.

#[tokio::test(start_paused = true)]
async fn f1_a_third_file_request_waits_and_gets_the_turn_that_frees() {
    let turns = FileTurns::default();
    let first = turns.take(device(1), FILE_TURN_WAIT).await.unwrap();
    let _second = turns.take(device(2), FILE_TURN_WAIT).await.unwrap();
    let waiting = {
        let turns = turns.clone();
        tokio::spawn(async move { turns.take(device(3), FILE_TURN_WAIT).await.is_some() })
    };
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert!(!waiting.is_finished(), "the third request waits");
    assert!(
        turns.sending().contains(&device(3)),
        "a device that waits for its file counts as connected (F3)"
    );
    drop(first);
    assert!(
        waiting.await.unwrap(),
        "the third request gets the freed turn"
    );
}

#[tokio::test(start_paused = true)]
async fn f1_a_file_request_that_gets_no_turn_in_its_wait_is_refused_and_no_longer_counts() {
    let turns = FileTurns::default();
    let _first = turns.take(device(1), FILE_TURN_WAIT).await.unwrap();
    let _second = turns.take(device(2), FILE_TURN_WAIT).await.unwrap();
    assert!(turns.take(device(3), FILE_TURN_WAIT).await.is_none());
    assert!(!turns.sending().contains(&device(3)));
}

#[test]
fn f1_a_file_is_too_slow_only_after_the_grace_and_below_the_rate_of_the_file_deadline() {
    let after = RATE_GRACE + Duration::from_secs(10);
    let at_rate = SLOWEST_BYTES_PER_SECOND * after.as_secs();
    assert!(!too_slow(0, RATE_GRACE), "a slow start is no fault");
    assert!(too_slow(at_rate - 1, after));
    assert!(!too_slow(at_rate, after));
}

#[tokio::test(start_paused = true)]
async fn f1_a_file_that_its_client_stops_reading_gives_its_turn_back() {
    let turns = FileTurns::default();
    let stalled = turns.take(device(1), FILE_TURN_WAIT).await.unwrap();
    let _second = turns.take(device(2), FILE_TURN_WAIT).await.unwrap();
    let counted = start_sending(stalled, Duration::from_mins(10));
    assert!(counted.counts(64 * 1024));
    tokio::time::sleep(RATE_GRACE + Duration::from_secs(2)).await;
    assert!(!counted.counts(64 * 1024), "the watch ended the file");
    assert!(turns.take(device(3), Duration::ZERO).await.is_some());
    assert!(!turns.sending().contains(&device(1)));
}

// F2 (ROL-012): a previous version that a device claims is no rollback that the hub told.

fn kept(text: &str) -> Kept {
    Kept {
        release: release(text, "0.0.0"),
        restore_needed: false,
        record: b"{ \"format\": 1 }\n".to_vec(),
        signature: "untrusted comment: signature\nRW...\n".to_owned(),
        file: PathBuf::from("/nonexistent/anima-daemon"),
        size: 4,
    }
}

#[test]
fn f2_a_device_on_0_2_3_that_claims_previous_0_3_0_is_not_served() {
    let held = [kept(NEW), kept(OLD)];
    let claims = with_said(machine(1), |said| said.previous = Some(version(NEW)));
    let request = UpdateRequest {
        version: NEW.to_owned(),
        target: "linux-x86_64".to_owned(),
    };
    let facts = (None, Some(version(OLD)));
    assert_eq!(served(&request, facts, claims.said.as_ref(), &held), None);
    assert_eq!(
        instruction(&claims, Aim::Back { press: None }, &[release(NEW, "0.0.0")]),
        None,
        "a rollback never tells a higher version"
    );
    let below = with_said(machine(1), |said| said.previous = Some(version("0.2.0")));
    let told = instruction(&below, Aim::Back { press: None }, &[]);
    let told = told.map(|told| told.version);
    assert_eq!(told, Some(version("0.2.0")));
}

// F3 (ROL-026, ROL-039): a download is no lost machine, and no first step is good with no pass.

fn first_step_started() -> Rollout {
    Rollout {
        version: version(NEW),
        steps: vec![
            Step {
                machines: vec![device(1)],
                started_at: Some(at(0)),
                good_at: None,
            },
            Step {
                machines: vec![device(2)],
                started_at: None,
                good_at: None,
            },
        ],
        pace: Pace::PRESSED,
        continued_after: Vec::new(),
    }
}

#[test]
fn f3_a_first_step_whose_machine_got_no_push_through_its_download_waits() {
    let mut downloading = machine(1);
    downloading.reach = Reach::NotConnected;
    assert_eq!(
        next(
            &first_step_started(),
            &[downloading, machine(2)],
            &[],
            at(60)
        ),
        Next::Wait,
        "the reviewer's case: not Good(0)"
    );
    assert_eq!(next(&first_step_started(), &[], &[], at(60)), Next::Wait);
    let passed = updated(machine(1), NEW);
    assert_eq!(
        next(&first_step_started(), &[passed, machine(2)], &[], at(60)),
        Next::Good(0)
    );
}

#[test]
fn f3_a_machine_that_gets_its_file_now_is_connected() {
    let mut silent = machine(1);
    silent.reach = Reach::NotConnected;
    let getting: [DeviceId; 1] = [device(1)];
    assert_eq!(silent.sending(&getting).reach, Reach::Connected);
    assert_eq!(silent.sending(&[device(2)]).reach, Reach::NotConnected);
}

// F5 (ROL-017): the folder of kept releases is locked, and a fetch in progress keeps its folder.

#[test]
fn f5_an_open_removes_only_the_incoming_folders_that_no_fetch_holds() {
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::open(root.path()).unwrap();
    let incoming = shelf.incoming().unwrap();
    let abandoned = root.path().join(".incoming-abandoned");
    std::fs::create_dir(&abandoned).unwrap();
    std::fs::write(abandoned.join(".lock"), b"").unwrap();
    Shelf::open(root.path()).unwrap();
    assert!(
        incoming.path().is_dir(),
        "a second hub keeps the fetch of the first"
    );
    assert!(!abandoned.exists());
    let path = incoming.path().to_owned();
    drop(incoming);
    assert!(!path.exists());
}

// F4 (ROL-022, ROL-052, LOG-005): an automatic start writes its audit entry and its event.

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn f4_an_automatic_start_writes_its_audit_entry_and_its_event(pool: PgPool) {
    let pve: DeviceId = "0190a000-0000-7000-8002-000000000001".parse().unwrap();
    let now = Utc::now();
    let update: BatchUpdate =
        serde_json::from_value(json!({ "target": "linux-x86_64", "switch": "on", "busy": false }))
            .unwrap();
    let arrival = Arrival {
        installed: Some(OLD),
        anima_os: false,
        update: Some(&update),
    };
    let mut conn = pool.acquire().await.unwrap();
    store::record(&mut conn, pve, arrival, now).await.unwrap();
    drop(conn);
    let held = Held {
        release: release(NEW, "0.1.0"),
        restore_needed: false,
        size: 4,
    };
    store::replace(&pool, &[held], now).await.unwrap();
    let tick = || Tick {
        now,
        hub_version: Some(version(NEW)),
        sending: Vec::new(),
    };
    let bus = Bus::new(16);
    advance(&pool, &bus, tick()).await.unwrap();
    advance(&pool, &bus, tick()).await.unwrap();

    let counted = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    assert_eq!(
        counted("SELECT count(*) FROM rollout.rollouts WHERE actor_kind = 'hub'").await,
        1
    );
    assert_eq!(
        counted(
            "SELECT count(*) FROM events.audit_log WHERE target_id = 'updates.rollout' \
             AND change->>'version' = '0.3.0' AND (change->>'automatic')::boolean"
        )
        .await,
        1
    );
    assert_eq!(
        counted(
            "SELECT count(*) FROM events.event_log \
             WHERE message = 'Automatic rollout of daemon 0.3.0 started to 1 machines.'"
        )
        .await,
        1
    );
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn f4_no_automatic_start_without_the_version_of_the_hub(pool: PgPool) {
    let now = Utc::now();
    let tick = Tick {
        now,
        hub_version: None,
        sending: Vec::new(),
    };
    advance(&pool, &Bus::new(4), tick).await.unwrap();
    let rollouts: i64 = sqlx::query_scalar("SELECT count(*) FROM rollout.rollouts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rollouts, 0);
}

// F6 (ROL-027): a pause that came after the turn read the rollout wins over its step mark.

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn f6_a_paused_rollout_starts_no_step(pool: PgPool) {
    let now = Utc::now();
    let steps = vec![vec![device(1)]];
    let begun = Begun {
        version: version(NEW),
        automatic: false,
        first_device: Some(device(1)),
        steps: &steps,
    };
    let mut tx = pool.begin().await.unwrap();
    let Opening::Opened(id) = store::begin(&mut tx, begun, now).await.unwrap() else {
        panic!("the rollout opens");
    };
    tx.commit().await.unwrap();
    let started = || {
        let pool = pool.clone();
        async move {
            let at: Option<chrono::DateTime<Utc>> =
                sqlx::query_scalar("SELECT started_at FROM rollout.steps WHERE position = 0")
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            at.is_some()
        }
    };
    let mut conn = pool.acquire().await.unwrap();
    store::mark(&mut conn, id, Mark::Paused(true), now)
        .await
        .unwrap();
    store::mark_step(&pool, id, StepMark::Started(0), now)
        .await
        .unwrap();
    assert!(!started().await, "the pause wins");
    store::mark(&mut conn, id, Mark::Paused(false), now)
        .await
        .unwrap();
    store::mark_step(&pool, id, StepMark::Started(0), now)
        .await
        .unwrap();
    assert!(started().await, "a running rollout starts its step");
}
