//! A2g. Synthetic owner keys and enrollment, actual browser and one-use factor checks.
//! Only the disposable test role can touch this lab. No build or device calls.
use super::{
    Bus, FIRST, Identity, Lab, PgPool, Recheck, Uuid, at, fresh_hosting_totp, lock_factor_account,
    lock_hosting_browser, operator,
};
use sha2::{Digest as _, Sha256};
use signed::{Challenge, Keys, Signed, Subject};
use sqlx::{PgConnection, Postgres, Transaction};
mod races;
mod signed;

struct Pairing {
    lab: Lab,
    pool: PgPool,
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
        Self { lab, pool }
    }

    async fn prepare(&self, keys: &Keys) -> Signed {
        let mut tx = self.pool.begin().await.unwrap();
        let who = &self.lab.browser;
        let (subject, tick) = lock(&mut tx, who).await.unwrap();
        let p = Challenge::new(subject, who, tick, keys);
        sqlx::query("INSERT INTO pairing_lab.challenge(operation,digest) VALUES($1,$2)")
            .bind(p.operation)
            .bind(Sha256::digest(p.transcript()).to_vec())
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        keys.accept(p)
    }

    async fn decide(&self, who: &Identity, signed: &Signed, code: Option<&str>) -> Option<i32> {
        let p = &signed.proposal;
        if p.browser != who.token() || p.operator != operator().id.to_string() || !signed.valid() {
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
        if stored != Sha256::digest(p.transcript()).to_vec() {
            return None;
        }
        let Some(code) = code else {
            return sqlx::query_scalar(
                "SELECT generation FROM pairing_lab.current_owner WHERE operation=$1 AND owner=$2",
            )
            .bind(p.operation)
            .bind(&p.owner)
            .fetch_optional(&mut *tx)
            .await
            .unwrap();
        };
        if p.subject != current
            || !(p.issued..p.issued + 300).contains(&tick)
            || used(&mut tx, p).await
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

async fn lock(tx: &mut Transaction<'_, Postgres>, who: &Identity) -> Option<(Subject, i32)> {
    if who.operator()?.id != operator().id || !lock_factor_account(tx, operator().id).await.unwrap()
    {
        return None;
    }
    let end = lock_hosting_browser(tx, who).await.unwrap()?;
    let subject = sqlx::query_as("SELECT * FROM pairing_lab.subject WHERE eligible FOR UPDATE")
        .fetch_optional(&mut **tx)
        .await
        .unwrap()?;
    let tick: i32 = sqlx::query_scalar("SELECT tick FROM pairing_lab.subject")
        .fetch_one(&mut **tx)
        .await
        .unwrap();
    (end > at(FIRST + tick)).then_some((subject, tick))
}

async fn used(db: &mut PgConnection, p: &Challenge) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM pairing_lab.decision WHERE owner=$1 OR operation=$2)",
    )
    .bind(&p.owner)
    .bind(p.operation)
    .fetch_one(db)
    .await
    .unwrap()
}

async fn record(db: &mut PgConnection, p: &Challenge) -> i32 {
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
    .bind(&p.owner)
    .execute(db)
    .await
    .unwrap();
    next
}
