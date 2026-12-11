//! The round of orders and the warning before a certificate ends, with the flow `DNS-01` behind
//! doubles of the authority and the zone (Section 12.5, CHK-007, NOT-006, task H22). The flow
//! itself is tested in `certificates/tests`. Nothing reaches a real authority.

use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};

use super::support::{FakeDns, HUB, new_route, now, settings};
use crate::{
    fleet::credentials::test_vault,
    work::routes::{
        self, Ordering,
        certificates::{
            acme::{
                Acme,
                OrderState::{Invalid, Ready, Valid},
            },
            tests::fakes::{FakeAuthority, FakeZone, acme},
        },
        proof::record_value,
    },
};

fn flow(authority: FakeAuthority) -> Acme<FakeAuthority> {
    acme(authority, &FakeZone::new(&Arc::new(FakeDns::default())))
}

async fn proven_route(pool: &sqlx::PgPool, dns: &FakeDns) -> routes::Route {
    let mut conn = pool.acquire().await.unwrap();
    let route = routes::add(
        (pool, &settings()),
        &mut conn,
        &new_route("photos.example.com", 3000),
        now(),
    )
    .await
    .unwrap()
    .route;
    dns.set_txt(
        "_anima.photos.example.com",
        &[record_value(HUB, &route.token)],
    );
    routes::check(&mut conn, (dns, &settings()), route.id, now())
        .await
        .unwrap();
    route
}

async fn channel_on_by_default(pool: &sqlx::PgPool) {
    sqlx::query(
        "INSERT INTO notifications.channels (id, name, kind, on_by_default) \
         VALUES (gen_random_uuid(), 'phone', 'webhook', true)",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn warnings(pool: &sqlx::PgPool) -> Vec<(String, Option<i64>)> {
    sqlx::query_as(
        "SELECT kind, (payload->>'days')::bigint FROM notifications.outbox \
         WHERE check_id IS NULL ORDER BY created_at, id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

fn days(count: i64) -> DateTime<Utc> {
    now() + TimeDelta::days(count)
}

db_test! {
    async fn a_round_orders_a_proven_name_and_renews_it_within_30_days(pool: PgPool) {
        let dns = FakeDns::default();
        let vault = test_vault();
        let issuer = flow(FakeAuthority::new(&[Ready, Valid, Ready, Valid]));
        let ordering = Ordering { db: &pool, vault: &vault, resolver: &dns, issuer: &issuer };
        assert_eq!(routes::order_due(ordering, now()).await.unwrap(), routes::Renewed::default());

        let route = proven_route(&pool, &dns).await;
        let first = routes::order_due(ordering, now()).await.unwrap();
        assert_eq!(first.stored, 1);
        assert_eq!(routes::order_due(ordering, days(59)).await.unwrap().stored, 0);
        assert_eq!(routes::order_due(ordering, days(61)).await.unwrap().stored, 1);
        let stored = routes::get(&pool, route.id).await.unwrap().certificate.unwrap();
        assert_eq!(stored.stored_at, days(61));
    }
}

db_test! {
    async fn a_refused_order_is_counted_and_does_not_stop_the_round(pool: PgPool) {
        let dns = FakeDns::default();
        let vault = test_vault();
        proven_route(&pool, &dns).await;
        let issuer = flow(FakeAuthority::new(&[Invalid]));
        let ordering = Ordering { db: &pool, vault: &vault, resolver: &dns, issuer: &issuer };
        let round = routes::order_due(ordering, now()).await.unwrap();
        assert_eq!(round, routes::Renewed { stored: 0, failed: 1 });
    }
}

db_test! {
    async fn each_threshold_warns_once_and_a_new_certificate_starts_again(pool: PgPool) {
        let dns = FakeDns::default();
        let vault = test_vault();
        let route = proven_route(&pool, &dns).await;
        channel_on_by_default(&pool).await;
        let mut authority = FakeAuthority::new(&[Ready, Valid]);
        authority.valid_for = TimeDelta::days(25);
        let issuer = flow(authority);
        let ordering = Ordering { db: &pool, vault: &vault, resolver: &dns, issuer: &issuer };
        routes::order_certificate(ordering, route.id, now()).await.unwrap();

        assert_eq!(routes::warn_expiring(&pool, now()).await.unwrap(), 0, "25 days left");
        assert_eq!(routes::warn_expiring(&pool, days(5)).await.unwrap(), 1, "20 days left");
        assert_eq!(routes::warn_expiring(&pool, days(6)).await.unwrap(), 0, "the same threshold");
        assert_eq!(routes::warn_expiring(&pool, days(19)).await.unwrap(), 1, "6 days left");
        let expected = vec![
            ("certificate_expiry".to_owned(), Some(20)),
            ("certificate_expiry".to_owned(), Some(6)),
        ];
        assert_eq!(warnings(&pool).await, expected);

        let mut renewing = FakeAuthority::new(&[Ready, Valid]);
        renewing.valid_for = TimeDelta::days(44);
        let renewing = flow(renewing);
        let ordering = Ordering { issuer: &renewing, ..ordering };
        assert!(routes::order_certificate(ordering, route.id, days(19)).await.unwrap());
        assert_eq!(routes::warn_expiring(&pool, days(25)).await.unwrap(), 1, "19 days left");
    }
}
