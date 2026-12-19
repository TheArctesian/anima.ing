//! A2y. Hold the attempt in the test client. A dropped reply cannot change the reviewed target.
use super::{FIRST, Lab, PgPool, RECOVERY, Uuid, approval::Attempt, at};

impl Lab {
    async fn registered(pool: &PgPool) -> Self {
        let mut lab = Self::new(pool).await;
        lab.register(0, "081804").await;
        lab
    }

    async fn register(&mut self, tick: i32, code: &str) {
        let browser = self.browser.clone();
        let now = FIRST + tick;
        let proposal = self.preview(1, "register", now).await.unwrap();
        assert!(self.confirm(&browser, proposal, ("", now)).await);
        let enable = self.preview(1, "enable", now).await.unwrap();
        assert!(self.confirm(&browser, enable, (code, now)).await);
    }

    // Keep the previous backend checked out until the new one has attached.
    // The new connection only needs the review operations, not setup.
    async fn reconnect_for_review(&mut self, pool: &PgPool) {
        let mut db = pool.acquire().await.unwrap();
        sqlx::raw_sql(RECOVERY).execute(&mut *db).await.unwrap();
        self.db = db;
    }

    async fn receipts(&mut self) -> Vec<(Uuid, Uuid, Uuid, i32, i32)> {
        sqlx::query_as(
            "SELECT review, intent, attempt, revision, confirmed FROM staging_lab.reviews ORDER BY revision",
        )
        .fetch_all(&mut *self.db)
        .await
        .unwrap()
    }
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2y_reconnect_recovers_only_the_current_exact_receipt(pool: PgPool) {
    let mut lab = Lab::registered(&pool).await;
    let browser = lab.browser.clone();
    let second = lab.second.clone();
    let linked = lab.linked.clone();
    let first = lab.propose(1, 10).await.unwrap();
    // Deliberately discard the committed response. Observe the database independently.
    let _ = lab.approve(&browser, first, 309).await;
    lab.reconnect_for_review(&pool).await;
    let original = lab.receipts().await;
    let receipt = original[0].0;
    assert_eq!(original, [(receipt, first.intent, first.id, 1, 309)]);
    let changed = Attempt {
        id: Uuid::now_v7(),
        ..first
    };
    assert!(lab.approve(&browser, changed, 309).await.is_none());
    assert!(lab.approve(&second, first, 310).await.is_none());
    assert!(lab.approve(&linked, first, 310).await.is_none());
    assert_eq!(lab.approve(&browser, first, 310).await, Some(receipt));
    assert!(lab.inspect(receipt, FIRST + 310).await);
    let expired = lab.propose(1, 311).await.unwrap();
    assert!(lab.approve(&browser, expired, 611).await.is_none());
    assert_eq!(lab.approve(&browser, first, 611).await, Some(receipt));
    assert_eq!(lab.receipts().await, original);

    let successor = lab.propose(1, 612).await.unwrap();
    let reused = Attempt {
        id: first.id,
        ..successor
    };
    assert!(lab.approve(&browser, reused, 613).await.is_none());
    let current = lab.approve(&browser, successor, 613).await.unwrap();
    assert_ne!(current, receipt);
    assert!(lab.approve(&browser, first, 614).await.is_none());
    assert!(!lab.inspect(receipt, FIRST + 614).await);
    assert_eq!(lab.approve(&browser, successor, 614).await, Some(current));
    let before = lab.receipts().await;
    assert_eq!(before.len(), 2);
    sqlx::query("UPDATE access.api_tokens SET expires_at=$1 WHERE id=$2")
        .bind(at(FIRST + 615))
        .bind(browser.token())
        .execute(&mut *lab.db)
        .await
        .unwrap();
    assert!(lab.approve(&browser, successor, 615).await.is_none());
    assert!(!lab.inspect(current, FIRST + 615).await);
    assert_eq!(lab.receipts().await, before);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2y_retiring_a_registration_ends_pending_and_confirmed_attempts(pool: PgPool) {
    let mut lab = Lab::registered(&pool).await;
    let browser = lab.browser.clone();
    let old = lab.propose(1, 1).await.unwrap();
    let receipt = lab.approve(&browser, old, 2).await.unwrap();
    let pending = lab.propose(1, 3).await.unwrap();
    let retire = lab.preview(1, "retire", FIRST + 4).await.unwrap();
    assert!(lab.confirm(&browser, retire, ("", FIRST + 4)).await);
    assert!(lab.approve(&browser, old, 5).await.is_none());
    lab.register(6, "050471").await;
    lab.reconnect_for_review(&pool).await;
    assert!(lab.approve(&browser, old, 7).await.is_none());
    assert!(lab.approve(&browser, pending, 7).await.is_none());
    assert!(!lab.inspect(receipt, FIRST + 7).await);
    let fresh = lab.propose(1, 8).await.unwrap();
    let replacement = lab.approve(&browser, fresh, 9).await.unwrap();
    assert_ne!(receipt, replacement);
    assert!(lab.inspect(replacement, FIRST + 9).await);
    assert_eq!(lab.receipts().await.len(), 2);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2y_reconnect_cannot_reseed_an_uncertain_witness(pool: PgPool) {
    let mut lab = Lab::registered(&pool).await;
    let browser = lab.browser.clone();
    let attempt = lab.propose(1, 1).await.unwrap();
    let receipt = lab.approve(&browser, attempt, 2).await.unwrap();
    let original = lab.receipts().await;
    sqlx::query("UPDATE pg_temp.recovery SET state='reserved'")
        .execute(&mut *lab.db)
        .await
        .unwrap();
    lab.reconnect_for_review(&pool).await;
    assert!(lab.approve(&browser, attempt, 3).await.is_none());
    assert!(!lab.inspect(receipt, FIRST + 3).await);
    assert!(lab.propose(1, 4).await.is_none());
    assert_eq!(lab.receipts().await, original);
    let held: bool = sqlx::query_scalar("SELECT state='hold' FROM pg_temp.recovery")
        .fetch_one(&mut *lab.db)
        .await
        .unwrap();
    assert!(held);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2y_revoked_browser_cannot_replay_while_the_receipt_is_current(pool: PgPool) {
    let mut lab = Lab::registered(&pool).await;
    let browser = lab.browser.clone();
    let attempt = lab.propose(1, 1).await.unwrap();
    let receipt = lab.approve(&browser, attempt, 2).await.unwrap();
    let original = lab.receipts().await;
    sqlx::query("DELETE FROM access.api_tokens WHERE id=$1")
        .bind(browser.token())
        .execute(&mut *lab.db)
        .await
        .unwrap();
    lab.reconnect_for_review(&pool).await;
    assert!(lab.approve(&browser, attempt, 3).await.is_none());
    assert!(!lab.inspect(receipt, FIRST + 3).await);
    assert_eq!(lab.receipts().await, original);
}

// A2i. Use the registered service and the same credentials across the
// disposable browser writer and the standalone inspection schema.
impl Lab {
    pub(crate) async fn unregistered(pool: &PgPool) -> Self {
        Self::new(pool).await
    }

    pub(crate) fn registration(&self) -> (&super::Identity, chrono::DateTime<chrono::Utc>) {
        (&self.browser, at(FIRST))
    }

    async fn check_setup_refusals(&mut self) {
        assert!(self.preview(1, "register", FIRST).await.is_none());
        assert!(self.preview(2, "register", FIRST).await.is_none());
        assert!(self.preview(2, "enable", FIRST).await.is_none());
        let wrong: Option<Uuid> =
            sqlx::query_scalar("SELECT pg_temp.setup_preview($1,1,'enable',$2)")
                .bind(self.second.token())
                .bind(FIRST)
                .fetch_one(&mut *self.db)
                .await
                .unwrap();
        assert!(wrong.is_none());
        assert!(!self.can_propose(0).await);
    }

    pub(crate) async fn supervise(&mut self) {
        sqlx::raw_sql(include_str!(
            "../../../../../tests/fixtures/staging_fence.sql"
        ))
        .execute(&mut *self.db)
        .await
        .unwrap();
        let browser = self.browser.clone();
        self.check_setup_refusals().await;
        let enable = self.preview(1, "enable", FIRST).await.unwrap();
        assert!(self.confirm(&browser, enable, ("081804", FIRST)).await);
        let other: Option<Uuid> = sqlx::query_scalar("SELECT pg_temp.review(2,1,1)")
            .fetch_one(&mut *self.db)
            .await
            .unwrap();
        assert!(other.is_none());
    }

    pub(crate) async fn can_propose(&mut self, tick: i32) -> bool {
        self.propose(1, tick).await.is_some()
    }

    pub(crate) async fn issue_review(&mut self, tick: i32) -> Uuid {
        let actor = self.browser.clone();
        let intent = self.propose(1, tick).await.unwrap();
        self.approve(&actor, intent, tick + 1).await.unwrap()
    }

    pub(crate) async fn disable_staging(&mut self, tick: i32) {
        let actor = self.browser.clone();
        let disable = self.preview(1, "disable", FIRST + tick).await.unwrap();
        assert!(self.confirm(&actor, disable, ("", FIRST + tick)).await);
    }

    pub(crate) fn reader(&self, tick: i32) -> (super::Identity, chrono::DateTime<chrono::Utc>) {
        let reader = super::Identity::for_staging(
            super::operator(),
            super::TokenKind::CommandLine,
            (
                self.linked.token(),
                crate::fleet::access::Declaration::default(),
            ),
            self.linked.expires_at().unwrap(),
        );
        (reader, at(FIRST + tick))
    }
}
