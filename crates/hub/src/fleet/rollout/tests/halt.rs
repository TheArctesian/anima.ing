//! U11 final pass H10a (ROL-022, ROL-027, LOG-005): a rollout that halts at a machine writes its
//! audit entry, with the actor Hub, and its one event in the transaction of the halt. These tests
//! need PostgreSQL.

use chrono::Utc;
use daemon_core::wire::BatchUpdate;
use serde_json::json;
use sqlx::PgPool;

use super::{NEW, OLD, version};
use crate::{
    fleet::{
        events::Bus,
        rollout::{
            running::advance::{Tick, advance},
            store::{self, Arrival, Begun, Opening, StepMark},
        },
    },
    ids::DeviceId,
};

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn rol_022_a_halt_at_a_machine_writes_its_audit_entry_and_one_event(pool: PgPool) {
    let pve: DeviceId = "0190a000-0000-7000-8002-000000000001".parse().unwrap();
    let now = Utc::now();
    let update: BatchUpdate = serde_json::from_value(json!({
        "target": "linux-x86_64", "switch": "on", "busy": false,
        "last": { "version": NEW, "result": "rolled_back", "cause": "no_check", "tries": 1 },
    }))
    .unwrap();
    let arrival = Arrival {
        installed: Some(OLD),
        anima_os: false,
        update: Some(&update),
    };
    let mut conn = pool.acquire().await.unwrap();
    store::record(&mut conn, pve, arrival, now).await.unwrap();
    drop(conn);
    let steps = vec![vec![pve]];
    let begun = Begun {
        version: version(NEW),
        automatic: false,
        first_device: Some(pve),
        steps: &steps,
    };
    let mut tx = pool.begin().await.unwrap();
    let Opening::Opened(id) = store::begin(&mut tx, begun, now).await.unwrap() else {
        panic!("the rollout opens");
    };
    tx.commit().await.unwrap();
    store::mark_step(&pool, id, StepMark::Started(0), now)
        .await
        .unwrap();
    let tick = || Tick {
        now,
        hub_version: None,
        sending: Vec::new(),
    };
    let bus = Bus::new(16);
    advance(&pool, &bus, tick()).await.unwrap();
    advance(&pool, &bus, tick()).await.unwrap();

    let counted = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .bind(pve.to_string())
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    assert_eq!(
        counted(
            "SELECT count(*) FROM events.audit_log WHERE target_id = 'updates.rollout' \
             AND operator_name = 'Anima' AND change->>'version' = '0.3.0' \
             AND change->>'device' = $1"
        )
        .await,
        1
    );
    assert_eq!(
        counted(
            "SELECT count(*) FROM events.event_log WHERE device_id::text = $1 \
             AND message LIKE 'The rollout of daemon 0.3.0 stopped:%'"
        )
        .await,
        1,
        "one event for the halt"
    );
}
