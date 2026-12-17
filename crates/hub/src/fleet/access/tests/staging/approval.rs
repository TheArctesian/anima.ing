//! The target review is separate from enabling staging. The synthetic clock here
//! starts at the first RFC time. The fixture maps two locked browser sessions to 1 and 2.
use super::{FIRST, Identity, Lab, Uuid, at, lock_factor_account, lock_hosting_browser, operator};
use sqlx::Acquire as _;

#[derive(Clone, Copy)]
pub(super) struct Attempt {
    pub(super) intent: Uuid,
    pub(super) id: Uuid,
}

impl Lab {
    pub(super) async fn propose(&mut self, slot: i32, tick: i32) -> Option<Attempt> {
        let mut tx = self.db.begin().await.unwrap();
        assert!(lock_factor_account(&mut tx, operator().id).await.unwrap());
        assert!(
            lock_hosting_browser(&mut tx, &self.browser)
                .await
                .unwrap()
                .is_some_and(|end| end > at(FIRST + tick))
        );
        let result: Option<Uuid> = sqlx::query_scalar("SELECT pg_temp.review(1,$1,$2)")
            .bind(slot)
            .bind(tick)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        result.map(|intent| Attempt {
            intent,
            id: Uuid::now_v7(),
        })
    }

    pub(super) async fn approve(
        &mut self,
        who: &Identity,
        attempt: Attempt,
        tick: i32,
    ) -> Option<Uuid> {
        let mut tx = self.db.begin().await.unwrap();
        if !lock_factor_account(&mut tx, operator().id).await.unwrap()
            || lock_hosting_browser(&mut tx, who)
                .await
                .unwrap()
                .is_none_or(|end| end <= at(FIRST + tick))
        {
            tx.rollback().await.unwrap();
            return None;
        }
        let session = if who.token() == self.browser.token() {
            1
        } else if who.token() == self.second.token() {
            2
        } else {
            return None;
        };
        let approved = sqlx::query_scalar("SELECT pg_temp.issue($1,$2,$3,$4)")
            .bind(session)
            .bind(attempt.intent)
            .bind(attempt.id)
            .bind(tick)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        approved
    }
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2u_setup_excludes_the_exact_five_minute_deadline(pool: sqlx::PgPool) {
    let mut lab = Lab::new(&pool).await;
    let actor = lab.browser.clone();
    let before = lab.preview(1, "register", FIRST).await.unwrap();
    let boundary = lab.preview(2, "register", FIRST).await.unwrap();
    assert!(lab.confirm(&actor, before, ("", FIRST + 299)).await);
    assert!(!lab.confirm(&actor, boundary, ("", FIRST + 300)).await);
    assert!(lab.preview(2, "enable", FIRST + 300).await.is_none());
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2u_lost_enable_response_cannot_spend_a_second_code_or_reapply(pool: sqlx::PgPool) {
    let mut lab = Lab::new(&pool).await;
    let actor = lab.browser.clone();
    let mut intents = Vec::new();
    for slot in [1, 2] {
        let register = lab.preview(slot, "register", FIRST).await.unwrap();
        assert!(lab.confirm(&actor, register, ("", FIRST)).await);
        intents.push(lab.preview(slot, "enable", FIRST).await.unwrap());
    }
    assert!(lab.confirm(&actor, intents[0], ("081804", FIRST)).await);
    assert!(!lab.confirm(&actor, intents[0], ("050471", FIRST + 2)).await);
    assert!(lab.confirm(&actor, intents[1], ("050471", FIRST + 2)).await);
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM staging_lab.entitlement WHERE eligible AND generation=2",
    )
    .fetch_one(&mut *lab.db)
    .await
    .unwrap();
    assert_eq!(count, 2);
}
