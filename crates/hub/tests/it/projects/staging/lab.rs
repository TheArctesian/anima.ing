//! A2ah. A model of the proposed design in the A2ah record, not production
//! code. Delete these tests when the A2ai implementation tests land.
//!
//! Two disposable stores and the change protocol between them. The
//! `staging_lab` tables are the staging store and `continuity_lab` is the
//! continuity record. The test plays the hub: it reserves in the continuity
//! record, commits in the staging store, then settles. Leaving out a step
//! models an interrupted commit.
//!
//! Assumptions: one tenant and one operator. No live writer other than the
//! test. Ticks are fixture inputs, not a clock. Both stores are schemas of one
//! disposable database, and each commit is its own transaction. A restore
//! copies one whole store while nothing else writes. The test is the trusted
//! first writer of a registration in both stores. Browser transport, fresh
//! codes and lock waits are not modelled. Session and slot numbers index
//! fixture rows only. They are not a proposed runtime key.
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// The reviewing browser session of the operator.
pub(super) const OWNER: i32 = 1;
/// The browser session that an administrator's reconciliation creates.
pub(super) const FRESH: i32 = 10;
pub(super) const STAGING: &str = "staging_lab";
pub(super) const CONTINUITY: &str = "continuity_lab";

pub(super) const DISABLE: &str = "UPDATE staging_lab.entitlement SET eligible=false,
    generation=generation+1 WHERE service='00000000-0000-0000-0000-000000000007'";
pub(super) const ENABLE: &str = "UPDATE staging_lab.entitlement SET eligible=true,
    generation=generation+1 WHERE service='00000000-0000-0000-0000-000000000007'";
/// The confirmation of slot 1 with its exact installation, without the operator's opt-in.
pub(super) const CONFIRM: &str = "UPDATE staging_lab.service
    SET confirmed=true, generation=generation+1 WHERE slot=1";
/// A re-enrollment of the machine of slot 1, an authority-reducing Metrics event.
pub(super) const REENROL: &str =
    "UPDATE staging_lab.installation SET enrollment=enrollment+1 WHERE app=31";
pub(super) const REREGISTER: &str = "UPDATE staging_lab.service
    SET registration=gen_random_uuid(), generation=generation+1 WHERE slot=1";

pub(super) async fn lab(pool: &PgPool) {
    let mut db = pool.acquire().await.unwrap();
    for script in [
        include_str!("../../../fixtures/staging_source.sql"),
        include_str!("../../../fixtures/staging_confirmation.sql"),
        include_str!("../../../fixtures/staging_continuity.sql"),
    ] {
        sqlx::raw_sql(script).execute(&mut *db).await.unwrap();
    }
}

/// One attempt to change one service at one fixture tick.
#[derive(Clone, Copy)]
pub(super) struct At {
    slot: i32,
    attempt: Uuid,
    tick: i32,
}

impl At {
    pub(super) fn new(slot: i32, tick: i32) -> Self {
        Self {
            slot,
            attempt: Uuid::now_v7(),
            tick,
        }
    }

    /// The same attempt again, later.
    pub(super) fn at(self, tick: i32) -> Self {
        Self { tick, ..self }
    }
}

/// The staging store statement of a change.
pub(super) enum Step {
    Confirm(i32, Uuid),
    Withdraw(i32, i32, Uuid),
    Run(&'static str),
}

/// What one staging transaction observes: registration, tenant recovery epoch and service stamp.
pub(super) type Seen = (Option<Uuid>, Option<Uuid>, Option<Vec<u8>>);
/// What the staging transaction of a change observes: the stamp before it, then everything after it.
pub(super) type Landed = (Option<Vec<u8>>, Seen);

const VERDICT: &str = "SELECT continuity_lab.verdict($1,$2,$3,$4,$5,$6)";

/// The project service that a request names. The request, not the staging store, gives it.
fn service(slot: i32) -> Uuid {
    Uuid::from_u128(0x10 * u128::try_from(slot - 1).unwrap() + 7)
}

async fn observe(db: &mut PgConnection, slot: i32) -> Seen {
    sqlx::query_as("SELECT * FROM staging_lab.observe($1)")
        .bind(slot)
        .fetch_one(db)
        .await
        .unwrap()
}

async fn ask(
    pool: &PgPool,
    sql: &'static str,
    (slot, seen): (i32, Seen),
    (op, tick): (Option<Uuid>, i32),
) -> String {
    sqlx::query_scalar(sql)
        .bind(service(slot))
        .bind(seen.0)
        .bind(seen.1)
        .bind(seen.2)
        .bind(op)
        .bind(tick)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The continuity verdict for a read. Only `ready` lets a read go on.
pub(super) async fn verdict(pool: &PgPool, slot: i32, tick: i32) -> String {
    let seen = observe(&mut pool.acquire().await.unwrap(), slot).await;
    ask(pool, VERDICT, (slot, seen), (None, tick)).await
}

/// The first commit. Returns the reserved registration or the refusal.
pub(super) async fn reserve(pool: &PgPool, at: At) -> Result<Option<Uuid>, String> {
    let seen = observe(&mut pool.acquire().await.unwrap(), at.slot).await;
    let registration = seen.0;
    let sql = "SELECT continuity_lab.reserve($1,$2,$3,$4,$5,$6)";
    match ask(pool, sql, (at.slot, seen), (Some(at.attempt), at.tick))
        .await
        .as_str()
    {
        "ready" | "resume" => Ok(registration),
        refused => Err(refused.to_owned()),
    }
}

/// The staging commit. It reads the stamp before the change and observes again
/// after it. `keep` false models a lost commit.
pub(super) async fn commit(
    pool: &PgPool,
    at: At,
    step: &Step,
    keep: bool,
) -> (Option<String>, Landed) {
    let mut tx = pool.begin().await.unwrap();
    let before = observe(&mut tx, at.slot).await.2;
    let answer = apply(&mut tx, at, step).await;
    let now = observe(&mut tx, at.slot).await;
    if keep {
        tx.commit().await.unwrap();
    } else {
        tx.rollback().await.unwrap();
    }
    (answer, (before, now))
}

async fn apply(db: &mut PgConnection, at: At, step: &Step) -> Option<String> {
    match *step {
        Step::Confirm(who, intent) => {
            sqlx::query_scalar("SELECT staging_lab.confirm($1,$2,$3,$4)::text")
                .bind(who)
                .bind(intent)
                .bind(at.attempt)
                .bind(at.tick)
                .fetch_one(db)
                .await
                .unwrap()
        }
        Step::Withdraw(who, revision, review) => {
            sqlx::query_scalar("SELECT staging_lab.withdraw($1,$2,$3,$4,$5)::text")
                .bind(who)
                .bind(at.slot)
                .bind(revision)
                .bind(review)
                .bind(at.tick)
                .fetch_one(db)
                .await
                .unwrap()
        }
        Step::Run(sql) => {
            sqlx::raw_sql(sql).execute(db).await.unwrap();
            Some("done".to_owned())
        }
    }
}

/// The last commit, with the stamps that the staging commit observed.
pub(super) async fn settle(pool: &PgPool, at: At, seen: Option<Uuid>, landed: Landed) -> bool {
    let (before, now) = landed;
    sqlx::query_scalar("SELECT continuity_lab.settle($1,$2,$3,$4,$5,$6)")
        .bind(seen)
        .bind(at.attempt)
        .bind(before)
        .bind(now.0)
        .bind(now.2)
        .bind(at.tick)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The whole change. A refusal leaves both stores as they were.
pub(super) async fn change(pool: &PgPool, at: At, step: Step) -> Result<Option<String>, String> {
    let seen = reserve(pool, at).await?;
    let (answer, now) = commit(pool, at, &step, true).await;
    assert!(
        settle(pool, at, seen, now).await,
        "the settle follows its commit"
    );
    Ok(answer)
}

/// A proposal is not continuity evidence: it can only follow the current head.
pub(super) async fn propose(pool: &PgPool, who: i32, slot: i32, tick: i32) -> Option<Uuid> {
    sqlx::query_scalar("SELECT staging_lab.propose($1,$2,$3)")
        .bind(who)
        .bind(slot)
        .bind(tick)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// A new receipt through the whole protocol, confirmed one tick after its proposal.
pub(super) async fn review(pool: &PgPool, who: i32, slot: i32, tick: i32) -> Uuid {
    let intent = propose(pool, who, slot, tick)
        .await
        .expect("a current proposal");
    let answer = change(pool, At::new(slot, tick + 1), Step::Confirm(who, intent)).await;
    answer.unwrap().expect("a receipt").parse().unwrap()
}

/// A read gives the page only with a ready verdict on the stamp of the same
/// staging snapshot. One statement reads both, so they share one snapshot.
pub(super) async fn inspect(
    pool: &PgPool,
    who: i32,
    (slot, review): (i32, Uuid),
    tick: i32,
) -> bool {
    let (registration, epoch, stamp, page): (Option<Uuid>, Option<Uuid>, Option<Vec<u8>>, bool) =
        sqlx::query_as(
            "SELECT o.*, staging_lab.inspectable($1,$2,$3,$4) FROM staging_lab.observe($2) o",
        )
        .bind(who)
        .bind(slot)
        .bind(review)
        .bind(tick)
        .fetch_one(pool)
        .await
        .unwrap();
    let seen = (registration, epoch, stamp);
    ask(pool, VERDICT, (slot, seen), (None, tick)).await == "ready" && page
}

/// Copies every table of each store to a labelled snapshot.
pub(super) async fn save(pool: &PgPool, stores: &[&str], label: &str) {
    copy(pool, "SELECT snapshot_lab.save($1,$2)", stores, label).await;
}

/// Puts every table of each store back from a labelled snapshot.
pub(super) async fn restore(pool: &PgPool, stores: &[&str], label: &str) {
    copy(pool, "SELECT snapshot_lab.restore($1,$2)", stores, label).await;
}

async fn copy(pool: &PgPool, sql: &'static str, stores: &[&str], label: &str) {
    for store in stores {
        sqlx::query(sql)
            .bind(store)
            .bind(label)
            .execute(pool)
            .await
            .unwrap();
    }
}

/// The administrator's fence and reconciliation after a known restore.
/// Returns the reopening confirmation and the fresh tenant recovery epoch.
pub(super) async fn fence(pool: &PgPool, tick: i32) -> (Uuid, Uuid) {
    let epoch = Uuid::now_v7();
    let confirmation: Uuid = sqlx::query_scalar("SELECT continuity_lab.fence($1,$2,$3)")
        .bind(epoch)
        .bind(FRESH)
        .bind(tick)
        .fetch_one(pool)
        .await
        .unwrap();
    let reconciled: bool = sqlx::query_scalar("SELECT staging_lab.reconcile($1,$2)")
        .bind(epoch)
        .bind(FRESH)
        .fetch_one(pool)
        .await
        .unwrap();
    assert!(reconciled);
    (confirmation, epoch)
}

/// The explicit reopening by the fresh browser session.
pub(super) async fn reopen(
    pool: &PgPool,
    who: i32,
    (confirmation, epoch): (Uuid, Uuid),
    tick: i32,
) -> bool {
    let observed: String = sqlx::query_scalar("SELECT staging_lab.observe_all()")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query_scalar("SELECT continuity_lab.reopen($1,$2,$3,$4,$5)")
        .bind(who)
        .bind(confirmation)
        .bind(epoch)
        .bind(observed)
        .bind(tick)
        .fetch_one(pool)
        .await
        .unwrap()
}

pub(super) async fn registration(pool: &PgPool, slot: i32) -> Uuid {
    sqlx::query_scalar("SELECT registration FROM staging_lab.service WHERE slot=$1")
        .bind(slot)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The continuity state of one registration, if the record names it.
pub(super) async fn state(pool: &PgPool, registration: Uuid) -> Option<String> {
    sqlx::query_scalar("SELECT state FROM continuity_lab.services WHERE registration=$1")
        .bind(registration)
        .fetch_optional(pool)
        .await
        .unwrap()
}
