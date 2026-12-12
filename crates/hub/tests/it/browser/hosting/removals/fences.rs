use std::{
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::{access::PublicOrigin, events::Bus},
    router_at,
    schema::build_schema,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::hub::dependencies;

use super::{
    NAME, PUBLIC, READ, approve, certificate, code, enrol, operator_cookie, post, prepare, refused,
    review, route, start,
};

pub(super) async fn certificate_during_approval(
    pool: &PgPool,
    id: Uuid,
    approving: impl Future<Output = Value>,
) -> Value {
    let mut other = pool.begin().await.unwrap();
    let backend: i32 = sqlx::query_scalar("select pg_backend_pid()")
        .fetch_one(&mut *other)
        .await
        .unwrap();
    let _: Uuid = sqlx::query_scalar("select id from routes.route where id = $1 for update")
        .bind(id)
        .fetch_one(&mut *other)
        .await
        .unwrap();
    let (answer, ()) = tokio::join!(approving, async {
        wait_for_approval(pool, backend).await;
        certificate(&mut *other, id).await;
        sqlx::query("insert into routes.traffic values ($1, 0, 0, 0, 0, $2)")
            .bind(id)
            .bind(start())
            .execute(&mut *other)
            .await
            .unwrap();
        other.commit().await.unwrap();
    });
    answer
}

async fn wait_for_approval(pool: &PgPool, backend: i32) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let blocked: bool = sqlx::query_scalar(
                "select exists(select 1 from pg_stat_activity
                       where datname = current_database() and $1 = any(pg_blocking_pids(pid)))",
            )
            .bind(backend)
            .fetch_one(pool)
            .await
            .unwrap();
            if blocked {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("approval must wait on the expected transaction lock");
}

struct ReviewClock(Mutex<DateTime<Utc>>);

impl Clock for ReviewClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h113_audit_failure_and_late_approval_roll_back_without_a_removal_signal(pool: PgPool) {
    let secret = enrol(&pool).await;
    let chosen = route(&pool, NAME).await;
    certificate(&pool, chosen).await;
    let (id, _) = prepare(&pool, &secret, chosen).await;
    let sign_in_at = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, sign_in_at)).await;
    let now = sign_in_at + TimeDelta::seconds(30);
    let clock = Arc::new(ReviewClock(Mutex::new(now)));
    let bus = Bus::new(16);
    let mut live = bus.subscribe();
    let router = router_at(
        build_schema(dependencies(&pool, clock.clone(), bus)),
        pool.clone(),
        Arc::new(FixedClock(now)),
        PublicOrigin::new(PUBLIC.to_owned()),
    );
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let checked = review(&router, &headers, &id).await;
    let fresh = code(&secret, now);
    sqlx::raw_sql(
        "create function hosting.h113_fixture_audit_failure() returns trigger language plpgsql
         as $$ begin raise exception 'synthetic route audit failure'; end; $$;
         create trigger h113_fixture_audit_failure before insert on events.audit_log
           for each row when (new.change ? 'hostingRequestId')
           execute function hosting.h113_fixture_audit_failure();",
    )
    .execute(&pool)
    .await
    .unwrap();
    refused(
        &approve(&router, &headers, &checked, &fresh).await,
        "INTERNAL",
    );
    let before = post(&router, &headers, READ, json!({ "id": chosen }))
        .await
        .json();
    assert_eq!(before["data"]["applicationRoute"]["id"], json!(chosen));
    let pending = review(&router, &headers, &id).await;
    assert_eq!(pending["request"]["state"], "PENDING_REVIEW");
    assert_eq!(pending["reviewDigest"], checked["reviewDigest"]);
    assert_eq!(
        pending["target"]["localRecords"],
        json!(["CERTIFICATE_AND_KEY"])
    );

    sqlx::query("drop trigger h113_fixture_audit_failure on events.audit_log")
        .execute(&pool)
        .await
        .unwrap();
    let mut audit_table = pool.begin().await.unwrap();
    let backend: i32 = sqlx::query_scalar("select pg_backend_pid()")
        .fetch_one(&mut *audit_table)
        .await
        .unwrap();
    sqlx::query("lock table events.audit_log in access exclusive mode")
        .execute(&mut *audit_table)
        .await
        .unwrap();
    let (expired, ()) = tokio::join!(approve(&router, &headers, &pending, &fresh), async {
        wait_for_approval(&pool, backend).await;
        *clock.0.lock().unwrap() = now + TimeDelta::seconds(30);
        audit_table.commit().await.unwrap();
    },);
    refused(&expired, "CONFLICT");
    assert!(
        expired["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("approval expired")
    );
    assert!(matches!(
        live.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Empty)
    ));
    let restored = post(&router, &headers, READ, json!({ "id": chosen }))
        .await
        .json();
    assert_eq!(restored["data"]["applicationRoute"]["id"], json!(chosen));

    *clock.0.lock().unwrap() = now;
    let retry = approve(&router, &headers, &pending, &fresh).await;
    assert_eq!(
        retry["data"]["approveHostingRouteRemoval"]["state"], "REMOVED",
        "{retry}"
    );
    assert!(matches!(
        live.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Empty)
    ));
}
