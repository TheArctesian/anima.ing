//! The ACME flow behind a double of the authority, the round of orders and the warning before a
//! certificate ends (Section 12.5, CHK-007, NOT-006, task H22). Nothing reaches a real authority.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};

use super::support::{FakeDns, HUB, KEY_PEM, name, new_route, now, settings};
use crate::{
    fleet::credentials::{Secret, test_vault},
    work::routes::{
        self, Ordering,
        certificates::{
            IssueError, Issuer,
            acme::{Acme, Answer, Answers, Authority, Downloaded, Order, OrderState, Polling},
        },
        names::RouteName,
        proof::record_value,
    },
};

const ANSWER: Answer = Answer([7; 32]);

/// An authority that walks through the states it is given, one for each read, and keeps the
/// answer that the proxy would show at each step.
struct FakeAuthority {
    states: Mutex<VecDeque<OrderState>>,
    answers: Arc<Answers>,
    seen: Mutex<Vec<Option<Answer>>>,
    valid_for: TimeDelta,
    refuse_download: bool,
}

impl FakeAuthority {
    fn new(answers: &Arc<Answers>, states: &[OrderState]) -> Self {
        Self {
            states: Mutex::new(states.iter().copied().collect()),
            answers: Arc::clone(answers),
            seen: Mutex::new(Vec::new()),
            valid_for: TimeDelta::days(90),
            refuse_download: false,
        }
    }

    fn see(&self, name: &str) {
        self.seen.lock().unwrap().push(self.answers.get(name));
    }
}

#[async_trait]
impl Authority for FakeAuthority {
    async fn order(&self, _name: &RouteName) -> Result<Order, IssueError> {
        Ok(Order {
            url: "https://acme.test/order/1".to_owned(),
            answer: ANSWER,
        })
    }

    async fn answered(&self, order: &Order) -> Result<(), IssueError> {
        assert_eq!(order.answer, ANSWER);
        Ok(())
    }

    async fn state(&self, _order: &Order) -> Result<OrderState, IssueError> {
        self.see("photos.example.com");
        Ok(self
            .states
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(OrderState::Pending))
    }

    async fn finalise(&self, _order: &Order, _name: &RouteName) -> Result<Secret, IssueError> {
        Ok(Secret::new(KEY_PEM.as_bytes().to_vec()))
    }

    async fn download(&self, _order: &Order) -> Result<Downloaded, IssueError> {
        if self.refuse_download {
            return Err(IssueError::Unavailable);
        }
        Ok(Downloaded {
            chain_pem: "-----BEGIN CERTIFICATE-----\nchain\n-----END CERTIFICATE-----\n".to_owned(),
            not_after: now() + self.valid_for,
        })
    }
}

fn acme(authority: FakeAuthority, answers: &Arc<Answers>) -> Acme<FakeAuthority> {
    Acme {
        authority,
        answers: Arc::clone(answers),
        polling: Polling {
            tries: 4,
            pause: Duration::ZERO,
        },
    }
}

use OrderState::{Invalid, Pending, Processing, Ready, Valid};

#[tokio::test]
async fn the_flow_shows_the_answer_only_while_the_order_runs() {
    let answers = Arc::new(Answers::default());
    let authority = FakeAuthority::new(&answers, &[Pending, Ready, Processing, Valid]);
    let issuer = acme(authority, &answers);
    let certificate = issuer.issue(&name("photos.example.com")).await.unwrap();
    assert_eq!(certificate.key_pem.expose(), KEY_PEM.as_bytes());
    assert_eq!(certificate.not_after, now() + TimeDelta::days(90));
    let seen = issuer.authority.seen.lock().unwrap().clone();
    assert_eq!(seen, vec![Some(ANSWER); 4]);
    assert_eq!(answers.get("photos.example.com"), None);
}

#[tokio::test]
async fn an_invalid_order_is_refused_and_a_slow_one_is_unavailable() {
    let answers = Arc::new(Answers::default());
    let refused = acme(FakeAuthority::new(&answers, &[Pending, Invalid]), &answers);
    let result = refused.issue(&name("photos.example.com")).await;
    assert!(matches!(result, Err(IssueError::Refused)));
    let slow = acme(FakeAuthority::new(&answers, &[]), &answers);
    let result = slow.issue(&name("photos.example.com")).await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    let mut failing = FakeAuthority::new(&answers, &[Ready, Valid]);
    failing.refuse_download = true;
    let result = acme(failing, &answers)
        .issue(&name("photos.example.com"))
        .await;
    assert!(matches!(result, Err(IssueError::Unavailable)));
    assert_eq!(
        answers.get("photos.example.com"),
        None,
        "no answer stays after a failure"
    );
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
        let answers = Arc::new(Answers::default());
        let issuer = acme(FakeAuthority::new(&answers, &[Ready, Valid, Ready, Valid]), &answers);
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
        let answers = Arc::new(Answers::default());
        let issuer = acme(FakeAuthority::new(&answers, &[Invalid]), &answers);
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
        let answers = Arc::new(Answers::default());
        let mut authority = FakeAuthority::new(&answers, &[Ready, Valid]);
        authority.valid_for = TimeDelta::days(25);
        let issuer = acme(authority, &answers);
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

        let mut renewing = FakeAuthority::new(&answers, &[Ready, Valid]);
        renewing.valid_for = TimeDelta::days(44);
        let renewing = acme(renewing, &answers);
        let ordering = Ordering { issuer: &renewing, ..ordering };
        assert!(routes::order_certificate(ordering, route.id, days(19)).await.unwrap());
        assert_eq!(routes::warn_expiring(&pool, days(25)).await.unwrap(), 1, "19 days left");
    }
}
