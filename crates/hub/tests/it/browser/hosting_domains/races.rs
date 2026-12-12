use std::{
    sync::{
        Arc,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};

use anima_hub::{
    clock::Clock,
    fleet::{access::PublicOrigin, events::Bus},
    router_at,
    schema::build_schema,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use sqlx::PgPool;

use super::{PREPARE, PUBLIC, SELECT, browser_token, code, cookie, manual, post};
use crate::hub::{Hub, dependencies, set_operator, start};

struct TestClock(AtomicI64);

impl Clock for TestClock {
    fn now(&self) -> DateTime<Utc> {
        DateTime::from_timestamp(self.0.load(Ordering::Relaxed), 0).expect("an instant")
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h115_expiry_while_waiting_for_the_request_lock_cannot_select_the_zone(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let draft = hub
        .post(Some(&login), PREPARE, manual("example.test"))
        .await;
    let id = draft["data"]["prepareHostingDomainConnection"]["id"]
        .as_str()
        .unwrap();
    let request_id = uuid::Uuid::parse_str(id).unwrap();

    let clock = Arc::new(TestClock(AtomicI64::new(start().timestamp())));
    let schema = build_schema(dependencies(&pool, clock.clone(), Bus::new(16)));
    let browser = router_at(
        schema,
        pool.clone(),
        clock.clone(),
        PublicOrigin::new(PUBLIC.to_owned()),
    );
    let cookie = cookie(&browser_token(&browser).await);
    let mut lock = pool.begin().await.unwrap();
    sqlx::query_scalar::<_, uuid::Uuid>(
        "select id from hosting_domains.requests where id = $1 for update",
    )
    .bind(request_id)
    .fetch_one(&mut *lock)
    .await
    .unwrap();

    let selection = tokio::spawn(async move {
        let headers = [("origin", PUBLIC), ("cookie", cookie.as_str())];
        post(
            &browser,
            &headers,
            SELECT,
            json!({ "id": request_id, "zone": "example.test" }),
        )
        .await
        .json()
    });
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let waiting: bool = sqlx::query_scalar(
                "select exists (select 1 from pg_stat_activity where datname = current_database()
                    and wait_event_type = 'Lock' and query like '%hosting_domains.requests%for update%')",
            ).fetch_one(&pool).await.unwrap();
            if waiting {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }).await.expect("selection waiting for the request lock");
    clock.0.store(
        (start() + TimeDelta::minutes(30)).timestamp(),
        Ordering::Relaxed,
    );
    lock.commit().await.unwrap();
    let refusal = selection.await.unwrap();
    assert_eq!(code(&refusal), "CONFLICT", "{refusal}");
    let zone: Option<String> =
        sqlx::query_scalar("select zone from hosting_domains.requests where id = $1")
            .bind(request_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(zone, None);
}
