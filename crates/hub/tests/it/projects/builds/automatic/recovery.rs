//! A5d (PRO-010, PRO-021, R-890). Join A5b and A5c in one disposable Hub.
//! The pre-bound operator, original review, source observation and terminal
//! result are synthetic. No real trigger, dispatch, grant or provider write.
use super::{
    Candidate, PgPool, Postgres, Signal, Transaction, Uuid, backend, decide, eligible, finish,
    imported, kit,
};
use crate::projects::Kit;
use serde_json::{Value, json};

type Tx<'a> = Transaction<'a, Postgres>;

struct Prepared {
    // Internal authorization context. A caller supplies only its identity and handle.
    reviewed: Candidate,
    handle: Uuid,
}

impl Prepared {
    async fn new(kit: &Kit) -> Self {
        let reviewed = imported(kit).await;
        for script in [
            include_str!("../../../../fixtures/build_visibility.sql"),
            include_str!("../../../../fixtures/build_decision.sql"),
        ] {
            sqlx::raw_sql(script).execute(&kit.pool).await.unwrap();
        }
        let handle = sqlx::query_scalar("SELECT handle FROM visibility.intent")
            .fetch_one(&kit.pool)
            .await
            .unwrap();
        Self { reviewed, handle }
    }

    // First lock the reviewed source as in A5b, then check the entire saved
    // review and active operator. An unconsumed request differs from a denial.
    async fn authorized(&self, tx: &mut Tx<'_>, who: i32, handle: Uuid) -> Option<bool> {
        let until = eligible(tx, &self.reviewed).await?;
        let consumed = sqlx::query_scalar(
            "SELECT b.consumed IS NOT NULL FROM visibility.intent b
             JOIN decision_review d ON d=b.approved
             JOIN visibility.principal p ON p.id=b.owner_id AND p.owner_id=p.id
                AND p.generation=b.generation AND p.kind='operator' AND p.active
             WHERE b.handle=$1 AND b.owner_id=$2 AND d.repository=$3
             FOR UPDATE OF b FOR SHARE OF p",
        )
        .bind(handle)
        .bind(who)
        .bind(self.reviewed.repository)
        .fetch_optional(&mut **tx)
        .await
        .unwrap()?;
        sqlx::query_scalar::<_, bool>("SELECT clock_timestamp()<$1")
            .bind(until)
            .fetch_one(&mut **tx)
            .await
            .unwrap()
            .then_some(consumed)
    }

    async fn signal(&self, tx: &mut Tx<'_>, signal: Signal) -> Option<Uuid> {
        if !self.authorized(tx, 1, self.handle).await? {
            decide(tx, &self.reviewed, signal).await?;
        }
        self.exact(tx).await.map(|(receipt, _)| receipt)
    }

    async fn recover(&self, tx: &mut Tx<'_>, who: i32, handle: Uuid) -> Option<Value> {
        if handle != self.handle || !self.authorized(tx, who, handle).await? {
            return None;
        }
        self.exact(tx).await.map(|(_, summary)| summary)
    }

    async fn exact(&self, tx: &mut Tx<'_>) -> Option<(Uuid, Value)> {
        sqlx::query_as(
            "SELECT d.receipt, visibility.summary(i.owner_id,r.handle,40)
             FROM visibility.intent i JOIN visibility.checkpoint c ON c.request=i.handle
             JOIN decision_receipt d ON d=c.decision AND d.receipt=i.consumed
             JOIN visibility.jobs j ON j=c.terminal
             JOIN visibility.receipt r ON r=c.summary AND r.job=j.id
                AND r.owner_id=i.owner_id AND r.owner_generation=i.generation
             WHERE i.handle=$1 AND NOT EXISTS
                (SELECT FROM jobs.source_build_submissions WHERE job=j.id)",
        )
        .bind(self.handle)
        .fetch_optional(&mut **tx)
        .await
        .unwrap()
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5d_lost_push_reply_and_competing_poll_recover_one_private_summary(pool: PgPool) {
    let kit = kit(&pool).await;
    let prepared = Prepared::new(&kit).await;
    let mut push = pool.begin().await.unwrap();
    let mut poll = pool.begin().await.unwrap();
    let pid = backend(&mut poll).await;
    assert_eq!(prepared.recover(&mut push, 1, prepared.handle).await, None);
    // Discard the first result. A different connection waits for the commit.
    assert!(prepared.signal(&mut push, Signal::Push).await.is_some());
    let ((), winner) = tokio::join!(
        finish(push, pid, true),
        prepared.signal(&mut poll, Signal::Poll)
    );
    let receipt = winner.unwrap();
    poll.commit().await.unwrap();

    let mut retry = pool.begin().await.unwrap();
    for other in [2, 3, 4] {
        assert_eq!(
            prepared.recover(&mut retry, other, prepared.handle).await,
            None
        );
    }
    for wrong in [receipt, Uuid::now_v7()] {
        assert_eq!(prepared.recover(&mut retry, 1, wrong).await, None);
    }
    assert_eq!(
        prepared.recover(&mut retry, 1, prepared.handle).await,
        Some(json!({"state":"done","attempt":1}))
    );
    assert_eq!(
        prepared.signal(&mut retry, Signal::Push).await,
        Some(receipt)
    );
    retry.commit().await.unwrap();
    let decisions: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT receipt,first_signal FROM decision_receipt")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(decisions, [(receipt, "push".to_owned())]);
    ordinary(&kit).await;
}

async fn ordinary(kit: &Kit) {
    let private: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM visibility.jobs WHERE audience='automatic'")
            .fetch_all(&kit.pool)
            .await
            .unwrap();
    assert_eq!(private.len(), 1);
    let query = "query($id:ID!){jobs{nodes{id}} job(id:$id){job{id} log} sourceBuild(id:$id){id}}";
    let reply = kit.post(query, json!({"id":private[0]})).await;
    assert_eq!(
        reply,
        json!({"data":{"jobs":{"nodes":[{"id":Uuid::from_u128(4)},{"id":Uuid::from_u128(2)}]},
        "job":null,"sourceBuild":null}})
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5d_rolled_back_poll_leaves_no_partial_job_or_receipt(pool: PgPool) {
    let prepared = Prepared::new(&kit(&pool).await).await;
    let mut tx = pool.begin().await.unwrap();
    let aborted = prepared.signal(&mut tx, Signal::Poll).await.unwrap();
    tx.rollback().await.unwrap();
    let mut next = pool.begin().await.unwrap();
    assert_eq!(observed(&mut next).await, (false, 0, 0, 0, 0));
    assert_eq!(prepared.recover(&mut next, 1, prepared.handle).await, None);
    let accepted = prepared.signal(&mut next, Signal::Poll).await.unwrap();
    assert_ne!(accepted, aborted);
    assert_eq!(observed(&mut next).await, (true, 1, 1, 1, 1));
    let origins: (String, String) = sqlx::query_as(
        "SELECT d.first_signal,j.parameters->>'trigger' FROM decision_receipt d
         JOIN visibility.intent i ON i.consumed=d.receipt
         JOIN visibility.checkpoint c ON c.request=i.handle
         JOIN visibility.jobs j ON j=c.terminal",
    )
    .fetch_one(&mut *next)
    .await
    .unwrap();
    assert_eq!(origins, ("poll".to_owned(), "push".to_owned()));
    next.commit().await.unwrap();
}

async fn observed(tx: &mut Tx<'_>) -> (bool, i64, i64, i64, i64) {
    sqlx::query_as(
        "SELECT consumed IS NOT NULL,
         (SELECT count(*) FROM decision_receipt),
         (SELECT count(*) FROM visibility.checkpoint),
         (SELECT count(*) FROM visibility.jobs WHERE audience='automatic'),
         (SELECT count(*) FROM visibility.receipt)
         FROM visibility.intent",
    )
    .fetch_one(&mut **tx)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5d_no_replacement_after_revocation_or_lost_evidence(pool: PgPool) {
    let kit = kit(&pool).await;
    let prepared = Prepared::new(&kit).await;
    let mut tx = pool.begin().await.unwrap();
    assert!(prepared.signal(&mut tx, Signal::Push).await.is_some());
    tx.commit().await.unwrap();
    for change in [
        "UPDATE decision_review SET enabled=false",
        "UPDATE decision_review SET revision=gen_random_uuid()",
        "UPDATE sources.accounts SET paused_at=now()",
        "UPDATE projects.repositories SET private=true",
        "UPDATE observed_head SET sha=repeat('ef',20)",
        "UPDATE observed_head SET valid_until=clock_timestamp()",
        "UPDATE visibility.principal SET active=false WHERE id=1",
        "UPDATE visibility.principal SET generation=2 WHERE id=1",
        "UPDATE visibility.intent SET handle=gen_random_uuid()",
        "UPDATE visibility.receipt SET current_review=false",
        "UPDATE visibility.receipt SET job=gen_random_uuid()",
        "UPDATE visibility.jobs SET attempt=attempt+1 WHERE decision=72",
        "UPDATE visibility.jobs SET limit_seconds=300 WHERE decision=72",
        "UPDATE visibility.jobs SET parameters='{}' WHERE decision=72",
        "UPDATE decision_receipt SET receipt=NULL",
        "DELETE FROM decision_receipt",
        "DELETE FROM visibility.checkpoint",
        "DELETE FROM visibility.jobs WHERE decision=72",
        "DELETE FROM visibility.receipt",
    ] {
        let mut tx = pool.begin().await.unwrap();
        let result = sqlx::query(change).execute(&mut *tx).await.unwrap();
        assert_eq!(result.rows_affected(), 1, "{change}");
        let before = observed(&mut tx).await;
        assert_eq!(
            prepared.recover(&mut tx, 1, prepared.handle).await,
            None,
            "{change}"
        );
        assert_eq!(
            prepared.signal(&mut tx, Signal::Poll).await,
            None,
            "{change}"
        );
        assert_eq!(observed(&mut tx).await, before, "{change}");
        tx.rollback().await.unwrap();
    }
    ordinary(&kit).await;
}
