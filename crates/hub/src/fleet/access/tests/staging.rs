//! A2u. Real Access functions, synthetic identities and a disposable DB.
//! No registered operation or traffic. The test supplies same-origin evidence and server time.
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{Acquire as _, PgPool, Postgres, pool::PoolConnection};
use std::sync::Arc;
use uuid::Uuid;

use super::{Grant, Identity, Scope, TokenKind, Vault, identity_of, operator, test_vault};
use crate::fleet::{
    access::{
        Recheck, fresh_hosting_totp, lock_factor_account, lock_hosting_browser,
        source_recovery_session, totp,
    },
    credentials::Secret,
    events::Bus,
};

mod admission;
mod approval;
mod replay;

const RECOVERY: &str = include_str!("../../../../tests/fixtures/staging_recovery.sql");

const FIRST: i32 = 1_111_111_109;

fn at(tick: i32) -> DateTime<Utc> {
    DateTime::from_timestamp(i64::from(tick), 0).unwrap()
}

pub(crate) struct Lab {
    db: PoolConnection<Postgres>,
    vault: Vault,
    browser: Arc<Identity>,
    second: Arc<Identity>,
    linked: Arc<Identity>,
}

impl Lab {
    async fn new(pool: &PgPool) -> Self {
        let mut db = pool.acquire().await.unwrap();
        for script in [
            include_str!("../../../../tests/fixtures/staging_source.sql"),
            include_str!("../../../../tests/fixtures/staging_confirmation.sql"),
            RECOVERY,
            include_str!("../../../../tests/fixtures/staging_setup.sql"),
        ] {
            sqlx::raw_sql(script).execute(&mut *db).await.unwrap();
        }
        let vault = test_vault(9);
        let owner = operator().id;
        let secret = Secret::new(b"12345678901234567890".to_vec()); // RFC 6238 Appendix B.
        let sealed = vault
            .seal(&secret, totp::context(owner).as_bytes())
            .unwrap();
        sqlx::query(
            "INSERT INTO access.operators(id,username,password_hash,totp_secret_enc,created_at)
                     VALUES ($1,'test','fixture',$2,$3)",
        )
        .bind(owner)
        .bind(sealed.to_bytes())
        .bind(at(FIRST - 1))
        .execute(&mut *db)
        .await
        .unwrap();
        let end = at(FIRST) + TimeDelta::hours(1);
        let browser = identity_of(TokenKind::Browser, Scope::Write, end);
        let second = identity_of(TokenKind::Browser, Scope::Write, end);
        let linked = Identity::new(
            operator(),
            Grant {
                token: Uuid::now_v7(),
                linked_command_line: true,
                ..Grant::plain(TokenKind::CommandLine, Scope::Write, end)
            },
        );
        sqlx::query("INSERT INTO access.api_tokens(id,operator_id,token_hash,scope,kind,created_at,expires_at,parent_id,computer)
            VALUES ($1,$4,decode(repeat('01',32),'hex'),'write','browser',$5,$6,NULL,NULL),
                   ($2,$4,decode(repeat('02',32),'hex'),'write','browser',$5,$6,NULL,NULL),
                   ($3,$4,decode(repeat('03',32),'hex'),'write','command_line',$5,$6,$1,'fixture')")
            .bind(browser.token()).bind(second.token()).bind(linked.token()).bind(owner).bind(at(FIRST-1)).bind(end)
            .execute(&mut *db).await.unwrap();
        Self {
            db,
            vault,
            browser: Arc::new(browser),
            second: Arc::new(second),
            linked: Arc::new(linked),
        }
    }

    async fn preview(&mut self, slot: i32, action: &str, tick: i32) -> Option<Uuid> {
        let mut tx = self.db.begin().await.unwrap();
        assert!(lock_factor_account(&mut tx, operator().id).await.unwrap());
        assert!(
            lock_hosting_browser(&mut tx, &self.browser)
                .await
                .unwrap()
                .is_some_and(|end| end > at(tick))
        );
        let result = sqlx::query_scalar("SELECT pg_temp.setup_preview($1,$2,$3,$4)")
            .bind(self.browser.token())
            .bind(slot)
            .bind(action)
            .bind(tick)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        result
    }

    async fn confirm(&mut self, who: &Identity, intent: Uuid, (code, tick): (&str, i32)) -> bool {
        let mut tx = self.db.begin().await.unwrap();
        if !lock_factor_account(&mut tx, operator().id).await.unwrap()
            || lock_hosting_browser(&mut tx, who)
                .await
                .unwrap()
                .is_none_or(|end| end <= at(tick))
        {
            tx.rollback().await.unwrap();
            return false;
        }
        let action: Option<String> = sqlx::query_scalar("SELECT pg_temp.setup_check($1,$2,$3)")
            .bind(who.token())
            .bind(intent)
            .bind(tick)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        let Some(action) = action else {
            tx.commit().await.unwrap();
            return false;
        };
        if action == "enable"
            && fresh_hosting_totp(&mut tx, (&self.vault, &Bus::new(4)), who, (code, at(tick)))
                .await
                .unwrap()
                != Recheck::Passed
        {
            tx.commit().await.unwrap();
            return false;
        }
        let committed: bool = sqlx::query_scalar("SELECT pg_temp.setup_commit($1,$2,$3)")
            .bind(who.token())
            .bind(intent)
            .bind(tick)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert!(committed);
        tx.commit().await.unwrap();
        true
    }

    async fn inspect(&mut self, receipt: Uuid, tick: i32) -> bool {
        let mut tx = self.db.begin().await.unwrap();
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
            .execute(&mut *tx)
            .await
            .unwrap();
        let allowed = source_recovery_session(&mut tx, &self.linked, at(tick))
            .await
            .unwrap()
            && sqlx::query_scalar::<_, bool>("SELECT pg_temp.inspect(1,$1,$2) AND EXISTS (SELECT FROM access.api_tokens WHERE id=$3 AND parent_id=$4)")
                .bind(receipt)
                .bind(tick - FIRST)
                .bind(self.linked.token())
                .bind(self.browser.token())
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        tx.commit().await.unwrap();
        allowed
    }
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2u_separate_service_opt_in_and_irreversible_review_invalidation(pool: PgPool) {
    let mut lab = Lab::new(&pool).await;
    let browser = lab.browser.clone();
    let linked = lab.linked.clone();
    let second = lab.second.clone();
    for slot in [1, 2] {
        assert!(lab.preview(slot, "enable", FIRST).await.is_none());
        let registration = lab.preview(slot, "register", FIRST).await.unwrap();
        assert!(!lab.confirm(&linked, registration, ("", FIRST)).await);
        assert!(!lab.confirm(&second, registration, ("", FIRST)).await);
        assert!(lab.confirm(&browser, registration, ("", FIRST)).await);
    }
    let enable = lab.preview(1, "enable", FIRST).await.unwrap();
    let sibling = lab.preview(2, "enable", FIRST).await.unwrap();
    let stale = lab.preview(1, "enable", FIRST).await.unwrap();
    assert!(!lab.confirm(&linked, enable, ("081804", FIRST)).await);
    assert!(!lab.confirm(&second, enable, ("081804", FIRST)).await);
    assert!(!lab.confirm(&browser, enable, ("", FIRST)).await);
    assert!(lab.confirm(&browser, enable, ("081804", FIRST)).await);
    assert!(!lab.confirm(&browser, sibling, ("081804", FIRST)).await);
    let intent = lab.propose(1, 10).await.unwrap();
    assert!(lab.approve(&linked, intent, 11).await.is_none());
    assert!(lab.approve(&second, intent, 11).await.is_none());
    let issued = lab.approve(&browser, intent, 11).await.unwrap();
    assert!(lab.inspect(issued, FIRST + 11).await);
    let blocked: bool = sqlx::query_scalar(
        "SELECT pg_temp.review(1,2,12) IS NULL AND pg_temp.review(4,1,12) IS NULL",
    )
    .fetch_one(&mut *lab.db)
    .await
    .unwrap();
    assert!(blocked);
    let old: Uuid = sqlx::query_scalar("SELECT pg_temp.review(1,1,12)")
        .fetch_one(&mut *lab.db)
        .await
        .unwrap();
    let disable = lab.preview(1, "disable", FIRST + 13).await.unwrap();
    assert!(!lab.confirm(&second, disable, ("", FIRST + 13)).await);
    assert!(lab.confirm(&browser, disable, ("", FIRST + 13)).await);
    assert!(!lab.inspect(issued, FIRST + 13).await);
    let next = FIRST + 14;
    for invalid in [enable, stale] {
        assert!(!lab.confirm(&browser, invalid, ("050471", next)).await);
    }
    let fresh = lab.preview(1, "enable", next).await.unwrap();
    assert!(lab.confirm(&browser, fresh, ("050471", next)).await);
    assert!(!lab.inspect(issued, next).await);
    assert!(
        sqlx::query_scalar::<_, bool>("SELECT pg_temp.issue(1,$1,gen_random_uuid(),15) IS NULL")
            .bind(old)
            .fetch_one(&mut *lab.db)
            .await
            .unwrap()
    );
    let intent = lab.propose(1, 16).await.unwrap();
    let current = lab.approve(&browser, intent, 17).await.unwrap();
    let expiry = FIRST + 18;
    assert!(lab.inspect(current, expiry).await);
    sqlx::query("UPDATE access.api_tokens SET expires_at=$1 WHERE id=$2")
        .bind(at(expiry))
        .bind(browser.token())
        .execute(&mut *lab.db)
        .await
        .unwrap();
    assert!(!lab.inspect(current, expiry).await);
    // Substituting another current browser of the same operator cannot revive the old link.
    sqlx::query("UPDATE access.api_tokens SET parent_id=$1 WHERE id=$2")
        .bind(second.token())
        .bind(linked.token())
        .execute(&mut *lab.db)
        .await
        .unwrap();
    assert!(!lab.inspect(current, expiry).await);
}
