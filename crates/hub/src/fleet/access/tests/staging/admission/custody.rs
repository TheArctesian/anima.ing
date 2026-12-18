//! A2ae. Model rehearsals of the self-hosted pairing transaction: concurrent replace and
//! withdraw in each order, revoke, lost reply and restore. They run the real pure check and the
//! real Access locks and code claim against the A2g lab schema, not a production store. Model
//! assumptions: one synthetic subject; its row lock stands for the device lock; `tick` is the
//! clock; a revoke is a new enrollment UUID; a restore is row deletion plus a fence; no writer
//! other than the test; no machine journal. Delete this file when the A2af store and mutation
//! tests cover the same four cases.
use super::{Action, Keys, Pairing, PgPool, Signed, blocked, commit_when_blocking};
use std::time::Duration;

const FIRST: Option<&str> = Some("081804");
const NEXT: Option<&str> = Some("050471");
const THIRD: Option<&str> = Some("266759");
const FOURTH: Option<&str> = Some("306183");

// A known restore returns the backup taken before the replacement to generation 2 was
// decided. The restore procedure keeps the Hub fenced until an explicit reopen.
const RESTORE: &str = "
    DELETE FROM pairing_lab.build WHERE generation=2;
    DELETE FROM pairing_lab.decision WHERE generation=2;
    UPDATE pairing_lab.subject SET generation=1, eligible=false;";

impl Pairing {
    async fn paired(&self, keys: &Keys) -> Signed {
        let pair = self.prepare(keys).await;
        assert_eq!(self.decide(&self.lab.browser, &pair, FIRST).await, Some(1));
        assert!(self.request(1).await);
        self.change("UPDATE pairing_lab.subject SET tick=2").await;
        pair
    }

    /// A replacement by a new key and a withdrawal by the current key, both for generation 1.
    async fn contest(pool: PgPool) -> (Self, Signed, Signed) {
        let lab = Self::new(pool).await;
        let keys = Keys::ephemeral();
        lab.paired(&keys).await;
        let replace = lab.prepare(&Keys::ephemeral()).await;
        let withdraw = lab.proposal(&keys, Some(Action::Withdraw)).await;
        (lab, replace, withdraw)
    }

    /// Decides `first` and `second` with the same code in a forced order: `first` holds the
    /// operator lock while it waits for the subject lock, so `second` queues behind it.
    async fn race(&self, first: &Signed, second: &Signed) -> (Option<i32>, Option<i32>) {
        let actor = &self.lab.browser;
        let mut hold = self.pool.begin().await.unwrap();
        sqlx::query("SELECT singleton FROM pairing_lab.subject FOR UPDATE")
            .execute(&mut *hold)
            .await
            .unwrap();
        let queued = async {
            blocked(&mut self.pool.acquire().await.unwrap(), 1).await;
            self.decide(actor, second, NEXT).await
        };
        let (won, lost, wait) = tokio::join!(
            self.decide(actor, first, NEXT),
            queued,
            tokio::time::timeout(Duration::from_secs(8), commit_when_blocking(hold, 2))
        );
        wait.unwrap();
        (won, lost)
    }
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2ae_a_replacement_that_wins_the_race_refuses_the_queued_withdrawal(pool: PgPool) {
    let (lab, replace, withdraw) = Pairing::contest(pool).await;
    assert_eq!(lab.race(&replace, &withdraw).await, (Some(2), None));
    assert_eq!(lab.ready().await, Vec::<i32>::new());
    assert!(!lab.request(1).await);
    // An unused later step shows that the stale state, not factor reuse, refuses the loser.
    lab.change("UPDATE pairing_lab.subject SET tick=32").await;
    let actor = &lab.lab.browser;
    assert_eq!(lab.decide(actor, &withdraw, THIRD).await, None);
    assert_eq!(lab.decide(actor, &replace, None).await, Some(2));
    assert!(lab.request(2).await);
    assert_eq!(lab.ready().await, [2]);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2ae_a_withdrawal_that_wins_the_race_refuses_the_queued_replacement(pool: PgPool) {
    let (lab, replace, withdraw) = Pairing::contest(pool).await;
    assert_eq!(lab.race(&withdraw, &replace).await, (Some(1), None));
    assert_eq!(lab.ready().await, Vec::<i32>::new());
    assert!(!lab.request(1).await);
    lab.change("UPDATE pairing_lab.subject SET tick=32").await;
    let actor = &lab.lab.browser;
    assert_eq!(lab.decide(actor, &replace, THIRD).await, None);
    assert!(!lab.request(2).await);
    assert_eq!(lab.ready().await, Vec::<i32>::new());
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2ae_revoke_that_wins_the_device_lock_refuses_the_waiting_replacement(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let keys = Keys::ephemeral();
    lab.paired(&keys).await;
    let next = Keys::ephemeral();
    let pending = lab.prepare(&next).await;
    let mut revoke = lab.pool.begin().await.unwrap();
    sqlx::query("UPDATE pairing_lab.subject SET enrollment=gen_random_uuid()")
        .execute(&mut *revoke)
        .await
        .unwrap();
    let (result, wait) = tokio::join!(
        lab.decide(actor, &pending, NEXT),
        tokio::time::timeout(Duration::from_secs(8), commit_when_blocking(revoke, 1))
    );
    wait.unwrap();
    assert_eq!(result, None);
    assert_eq!(lab.ready().await, Vec::<i32>::new());
    assert!(!lab.request(1).await);
    // The owner of the revoked enrollment can no longer act on the new one.
    let withdraw = lab.proposal(&keys, Some(Action::Withdraw)).await;
    assert_eq!(lab.decide(actor, &withdraw, NEXT).await, None);
    let fresh = lab.prepare(&next).await;
    assert_eq!(lab.decide(actor, &fresh, NEXT).await, Some(2));
    assert!(lab.request(2).await);
    assert_eq!(lab.ready().await, [2]);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2ae_lost_reply_reads_one_receipt_and_never_acts_twice(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let keys = Keys::ephemeral();
    let pair = lab.prepare(&keys).await;
    // A refused factor leaves the challenge open for a retry with an unused code.
    assert_eq!(lab.decide(actor, &pair, Some("000000")).await, None);
    assert_eq!(lab.decide(actor, &pair, None).await, None);
    assert_eq!(lab.decide(actor, &pair, FIRST).await, Some(1));
    assert!(lab.request(1).await);
    lab.change("UPDATE pairing_lab.subject SET tick=2").await;
    // The reply is lost. A retry with a new code does not act and does not use the code.
    assert_eq!(lab.decide(actor, &pair, NEXT).await, None);
    assert_eq!(lab.decide(actor, &pair, None).await, Some(1));
    assert_eq!(lab.decide(actor, &pair, None).await, Some(1));
    assert_eq!(lab.decide(&lab.lab.second, &pair, None).await, None);
    assert_eq!(lab.ready().await, [1]);
    let next = Keys::ephemeral();
    let replace = lab.prepare(&next).await;
    assert_eq!(lab.decide(actor, &replace, NEXT).await, Some(2));
    assert_eq!(lab.decide(actor, &pair, None).await, None);
    assert_eq!(lab.decide(actor, &replace, None).await, Some(2));
    assert_eq!(lab.ready().await, Vec::<i32>::new());
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2ae_known_restore_fences_restored_approvals_until_a_fresh_pairing(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let first = Keys::ephemeral();
    let pair = lab.paired(&first).await;
    // Signed and in the backup, but never submitted before the backup was taken.
    let held = lab.prepare(&Keys::ephemeral()).await;
    let replace = lab.prepare(&Keys::ephemeral()).await;
    assert_eq!(lab.decide(actor, &replace, NEXT).await, Some(2));
    assert!(lab.request(2).await);
    sqlx::raw_sql(RESTORE).execute(&lab.pool).await.unwrap();
    assert_eq!(lab.ready().await, Vec::<i32>::new());
    lab.change("UPDATE pairing_lab.subject SET tick=32").await;
    assert_eq!(lab.decide(actor, &held, THIRD).await, None);
    lab.change("UPDATE pairing_lab.subject SET eligible=true")
        .await;
    for restored in [&held, &replace] {
        assert_eq!(lab.decide(actor, restored, THIRD).await, None);
    }
    assert_eq!(lab.decide(actor, &pair, None).await, None);
    assert!(!lab.request(1).await);
    let fresh = lab.prepare(&Keys::ephemeral()).await;
    assert_eq!(lab.decide(actor, &fresh, THIRD).await, Some(2));
    assert!(lab.request(2).await);
    assert_eq!(lab.ready().await, [2]);
    // The Hub refuses a key that the restored rows hold. The key whose decision the restore
    // erased (`replace`) is unknown to the Hub; only the retired-key list of the machine
    // journal, which this model does not have, can refuse it.
    lab.change("UPDATE pairing_lab.subject SET tick=62").await;
    let retired = lab.prepare(&first).await;
    assert_eq!(lab.decide(actor, &retired, FOURTH).await, None);
    assert_eq!(lab.ready().await, [2]);
}
