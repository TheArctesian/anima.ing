//! A2i. Read the actual A2u receipt through the disposable A2t GraphQL schema.
//! The test supplies same-origin browser evidence. No CLI transport or real grant.
use super::{
    Change, FixedClock, KEY, PgPool, Uuid, Value, access::tests::StagingLab, change, json, read,
};
use std::sync::Arc;

struct Inspection {
    lab: StagingLab,
    binding: Uuid,
    tick: i32,
}

impl Inspection {
    async fn new(pool: &PgPool) -> Self {
        let lab = StagingLab::supervised(pool).await;
        sqlx::raw_sql(include_str!("issued.sql"))
            .execute(pool)
            .await
            .unwrap();
        let binding =
            sqlx::query_scalar("SELECT registration FROM staging_lab.service WHERE slot=1")
                .fetch_one(pool)
                .await
                .unwrap();
        Self {
            lab,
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
            "projectId":Uuid::from_u128(6),"serviceId":Uuid::from_u128(7),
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
