//! A2g. Synthetic owner keys and enrollment, actual browser and one-use factor checks.
//! Only the disposable test role can touch this lab. No build or device calls.
use super::{
    Bus, FIRST, Identity, Lab, PgPool, Recheck, Uuid, at, fresh_hosting_totp, lock_factor_account,
    lock_hosting_browser, operator,
};
use daemon_core::pairing::{Action, Current, Subject};
use signed::{Authorities, Challenge, Keys, Row, Signed};
use sqlx::{PgConnection, Postgres, Transaction};
mod controls;
mod custody;
mod races;
mod signed;

struct Pairing {
    lab: Lab,
    pool: PgPool,
    trust: Authorities,
}

impl Pairing {
    async fn new(pool: PgPool) -> Self {
        let lab = Lab::new(&pool).await;
        sqlx::raw_sql(include_str!(
            "../../../../../tests/fixtures/owner/pairing.sql"
        ))
        .execute(&pool)
        .await
        .unwrap();
        Self {
            lab,
            pool,
            trust: Authorities::provision(),
        }
    }

    async fn prepare(&self, keys: &Keys) -> Signed {
        self.proposal(keys, None).await
    }

    async fn proposal(&self, keys: &Keys, action: Option<Action>) -> Signed {
        let mut tx = self.pool.begin().await.unwrap();
        let who = &self.lab.browser;
        let (subject, tick) = lock(&mut tx, who).await.unwrap();
        let action = action.unwrap_or(if subject.generation == 0 {
            Action::Pair
        } else {
            Action::Replace
        });
        let p = Authorities::propose((subject, tick), self.trust.sessions(who), keys, action);
        sqlx::query("INSERT INTO pairing_lab.challenge(operation,digest) VALUES($1,$2)")
            .bind(p.operation)
            .bind(p.digest().to_vec())
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        self.trust.sign(p, keys)
    }

    async fn decide(&self, who: &Identity, signed: &Signed, code: Option<&str>) -> Option<i32> {
        let p = &signed.proposal;
        if p.sessions != self.trust.sessions(who) {
            return None;
        }
        let mut tx = self.pool.begin().await.unwrap();
        let (current, tick) = lock(&mut tx, who).await?;
        let stored: Vec<u8> =
            sqlx::query_scalar("SELECT digest FROM pairing_lab.challenge WHERE operation=$1")
                .bind(p.operation)
                .fetch_optional(&mut *tx)
                .await
                .unwrap()?;
        if stored != p.digest() || i64::from(tick) >= self.trust.until {
            return None;
        }
        let Some(code) = code else {
            return sqlx::query_scalar(
                "SELECT generation FROM pairing_lab.current_owner WHERE operation=$1 AND owner=$2",
            )
            .bind(p.operation)
            .bind(p.owner.as_slice())
            .fetch_optional(&mut *tx)
            .await
            .unwrap();
        };
        let live = Current {
            subject: current,
            sessions: self.trust.sessions(who),
            valid_until: self.trust.until,
            pending_digest: stored.try_into().ok()?,
        };
        if !p.matches(Some(&live), &signed.proof, i64::from(tick)) || unavailable(&mut tx, p).await
        {
            return None;
        }
        let result = fresh_hosting_totp(
            &mut tx,
            (&self.lab.vault, &Bus::new(4)),
            who,
            (code, at(FIRST + tick)),
        )
        .await
        .unwrap();
        if result != Recheck::Passed {
            tx.commit().await.unwrap();
            return None;
        }
        let next = record(&mut tx, p).await;
        tx.commit().await.unwrap();
        Some(next)
    }

    async fn request(&self, generation: i32) -> bool {
        let mut tx = self.pool.begin().await.unwrap();
        sqlx::query("SELECT singleton FROM pairing_lab.subject FOR UPDATE")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        let result = sqlx::query(
            "INSERT INTO pairing_lab.build(request,job,attempt,generation)
            SELECT gen_random_uuid(),gen_random_uuid(),1,generation
            FROM pairing_lab.current_owner WHERE generation=$1",
        )
        .bind(generation)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
        result.rows_affected() == 1
    }
}

/// Waits until `sessions` sessions of this test database wait for a lock.
async fn blocked(db: &mut PgConnection, sessions: i64) {
    loop {
        // A transaction keeps one snapshot of the sessions unless it is cleared.
        sqlx::query("SELECT pg_stat_clear_snapshot()")
            .execute(&mut *db)
            .await
            .unwrap();
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
             WHERE datname=current_database() AND cardinality(pg_blocking_pids(pid)) > 0",
        )
        .fetch_one(&mut *db)
        .await
        .unwrap();
        if waiting >= sessions {
            return;
        }
        tokio::task::yield_now().await;
    }
}

/// Commits `tx` once `sessions` sessions of this test database wait for a lock.
async fn commit_when_blocking(mut tx: Transaction<'_, Postgres>, sessions: i64) {
    blocked(&mut tx, sessions).await;
    tx.commit().await.unwrap();
}

async fn lock(tx: &mut Transaction<'_, Postgres>, who: &Identity) -> Option<(Subject, i32)> {
    if who.operator()?.id != operator().id || !lock_factor_account(tx, operator().id).await.unwrap()
    {
        return None;
    }
    let end = lock_hosting_browser(tx, who).await.unwrap()?;
    let subject: Row = sqlx::query_as(
        "SELECT * FROM pairing_lab.subject s WHERE eligible
         AND NOT EXISTS (SELECT FROM pairing_lab.withdrawal w WHERE w.generation=s.generation)
         FOR UPDATE OF s",
    )
    .fetch_optional(&mut **tx)
    .await
    .unwrap()?;
    let tick: i32 = sqlx::query_scalar("SELECT tick FROM pairing_lab.subject")
        .fetch_one(&mut **tx)
        .await
        .unwrap();
    let previous = sqlx::query_scalar(
        "SELECT d.owner FROM pairing_lab.decision d JOIN pairing_lab.subject USING(generation)",
    )
    .fetch_optional(&mut **tx)
    .await
    .unwrap();
    (end > at(FIRST + tick)).then_some((subject.subject(previous), tick))
}

// Historical keys must not be reused. Only the owner that is still current
// for this exact enrollment and epoch can complete cooperative withdrawal.
async fn unavailable(db: &mut PgConnection, p: &Challenge) -> bool {
    if p.action == Action::Withdraw {
        return sqlx::query_scalar(
            "SELECT NOT EXISTS(SELECT FROM pairing_lab.current_owner WHERE owner=$1 AND generation=$2)",
        )
        .bind(p.owner.as_slice())
        .bind(p.subject.generation)
        .fetch_one(db)
        .await
        .unwrap();
    }
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM pairing_lab.decision WHERE owner=$1 OR operation=$2)",
    )
    .bind(p.owner.as_slice())
    .bind(p.operation)
    .fetch_one(db)
    .await
    .unwrap()
}

async fn record(db: &mut PgConnection, p: &Challenge) -> i32 {
    if p.action == Action::Withdraw {
        sqlx::query("UPDATE pairing_lab.subject SET eligible=false")
            .execute(&mut *db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO pairing_lab.withdrawal(generation,operation) VALUES ($1,$2)")
            .bind(p.subject.generation)
            .bind(p.operation)
            .execute(db)
            .await
            .unwrap();
        return p.subject.generation;
    }
    let next = sqlx::query_scalar(
        "UPDATE pairing_lab.subject SET generation=generation+1
        WHERE generation=$1 RETURNING generation",
    )
    .bind(p.subject.generation)
    .fetch_one(&mut *db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO pairing_lab.decision(generation,operation,hub,device,enrollment,epoch,owner)
        SELECT generation,$1,hub,device,enrollment,epoch,$2 FROM pairing_lab.subject",
    )
    .bind(p.operation)
    .bind(p.owner.as_slice())
    .execute(db)
    .await
    .unwrap();
    next
}
