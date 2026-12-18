//! A2i. Read the actual A2u receipt through the disposable A2t GraphQL schema.
//! The test supplies same-origin browser evidence. No CLI transport or real grant.
use super::{
    Change, FixedClock, KEY, PgPool, Uuid, Value, access::tests::StagingLab, change, json, read,
};
use crate::work::projects::register_service;
use std::sync::Arc;

struct Inspection {
    lab: StagingLab,
    binding: Uuid,
    service: Uuid,
    tick: i32,
}

impl Inspection {
    async fn new(pool: &PgPool) -> Self {
        let mut lab = StagingLab::unregistered(pool).await;
        sqlx::raw_sql(
            "INSERT INTO extensions.switches VALUES ('projects',true,'2029-01-01','fixture');
             INSERT INTO access.permitted_networks(id,cidr,label)
             VALUES(gen_random_uuid(),'192.0.2.0/24','fixture');",
        )
        .execute(pool)
        .await
        .unwrap();
        let (service, binding) = register_service(pool, lab.registration()).await;
        sqlx::raw_sql(include_str!("registration.sql"))
            .execute(pool)
            .await
            .unwrap();
        lab.supervise().await;
        sqlx::raw_sql(include_str!("issued.sql"))
            .execute(pool)
            .await
            .unwrap();
        Self {
            lab,
            service,
            binding,
            tick: 30,
        }
    }

    async fn inspect(
        &self,
        pool: &PgPool,
        selection: (Uuid, i32),
        during: Option<Change>,
    ) -> Value {
        let (reader, now) = self.lab.reader(self.tick);
        let (receipt, revision) = selection;
        let input = json!({"bindingId":self.binding,"revision":revision,"reviewId":receipt});
        read(pool, reader, input, (during, Arc::new(FixedClock(now)))).await
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2i_linked_inspection_follows_only_the_exact_current_browser_review(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let first = (service.lab.issue_review(1).await, 1);
    let hidden = json!({"data":{(KEY):null}});
    assert_eq!(
        service.inspect(&pool, first, None).await,
        json!({"data":{(KEY):{
            "bindingId":service.binding,"revision":1,"reviewId":first.0,
            "projectId":Uuid::from_u128(6),"serviceId":service.service,
            "applicationId":Uuid::from_u128(8),"environment":"staging",
            "deviceId":"0190a000-0000-7000-8002-000000000002"
        }}})
    );
    let next = (service.lab.issue_review(31).await, 2);
    service.tick = 33;
    assert_eq!(service.inspect(&pool, first, None).await, hidden);
    assert_eq!(
        service.inspect(&pool, next, None).await["data"][KEY]["reviewId"],
        json!(next.0)
    );
    service.lab.disable_staging(34).await;
    service.tick = 35;
    assert_eq!(service.inspect(&pool, next, None).await, hidden);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2i_source_round_trip_and_uncertain_recovery_withhold_inspection(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let review = (service.lab.issue_review(1).await, 1);
    let hidden = json!({"data":{(KEY):null}});
    let pause = Change("UPDATE sources.accounts SET paused_at=now()");
    assert_eq!(service.inspect(&pool, review, Some(pause)).await, hidden);
    change(&pool, "UPDATE sources.accounts SET paused_at=NULL").await;
    assert_eq!(service.inspect(&pool, review, None).await, hidden);
    assert!(!service.lab.can_propose(31).await);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2i_receipt_is_withheld_if_recovery_is_held_during_the_read(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let review = (service.lab.issue_review(1).await, 1);
    let hold = Change("UPDATE staging_lab.witness SET state='hold'");
    assert_eq!(
        service.inspect(&pool, review, Some(hold)).await,
        json!({"data":{(KEY):null}})
    );
    assert!(!service.lab.can_propose(31).await);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2i_lost_parent_withholds_issued_review(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let review = (service.lab.issue_review(1).await, 1);
    let expire = Change(
        "UPDATE access.api_tokens SET expires_at=created_at+interval '1 second'
        WHERE id=(SELECT parent_id FROM access.api_tokens WHERE kind='command_line')",
    );
    let response = service.inspect(&pool, review, Some(expire)).await;
    assert_eq!(
        response["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{response}"
    );
    assert!(response["data"][KEY].is_null());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2i_lost_link_withholds_issued_review(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let review = (service.lab.issue_review(1).await, 1);
    let unlink = Change("DELETE FROM access.api_tokens WHERE kind='command_line'");
    let response = service.inspect(&pool, review, Some(unlink)).await;
    assert_eq!(
        response["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{response}"
    );
    assert!(response["data"][KEY].is_null());
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2ad_linked_review_requires_the_current_registration(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let review = (service.lab.issue_review(1).await, 1);
    let hidden = json!({"data":{(KEY):null}});
    let before = service.inspect(&pool, review, None).await;
    assert_eq!(before["data"][KEY]["bindingId"], json!(service.binding));
    assert_eq!(before["data"][KEY]["serviceId"], json!(service.service));
    let lost = Change("DELETE FROM staging_lab.receipt");
    assert_eq!(service.inspect(&pool, review, Some(lost)).await, hidden);
    assert!(!service.lab.can_propose(31).await);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2ad_sibling_and_replaced_registration_cannot_supply_a_review(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let review = (service.lab.issue_review(1).await, 1);
    let hidden = json!({"data":{(KEY):null}});
    let exact = service.binding;
    service.binding =
        sqlx::query_scalar("SELECT registration FROM staging_lab.service WHERE slot=2")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(service.inspect(&pool, review, None).await, hidden);
    service.binding = exact;
    change(
        &pool,
        "UPDATE staging_lab.service SET registration=gen_random_uuid() WHERE slot=1",
    )
    .await;
    assert_eq!(service.inspect(&pool, review, None).await, hidden);
    assert!(!service.lab.can_propose(31).await);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2ad_reopening_registration_requires_fresh_evidence(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let review = (service.lab.issue_review(1).await, 1);
    change(&pool, "UPDATE staging_lab.authority SET held=true").await;
    change(&pool, "UPDATE staging_lab.authority SET held=false").await;
    assert_eq!(
        service.inspect(&pool, review, None).await,
        json!({"data":{(KEY):null}})
    );
    assert!(!service.lab.can_propose(31).await);
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../tests/fixtures", scripts("devices"))
)]
async fn a2ad_another_browser_of_the_same_owner_cannot_replace_the_parent(pool: PgPool) {
    let mut service = Inspection::new(&pool).await;
    let review = (service.lab.issue_review(1).await, 1);
    change(
        &pool,
        "UPDATE access.api_tokens child SET parent_id=other.id FROM access.api_tokens other
        WHERE child.kind='command_line' AND other.kind='browser' AND other.id<>child.parent_id",
    )
    .await;
    let result = service.inspect(&pool, review, None).await;
    assert_eq!(result, json!({"data":{(KEY):null}}));
}
