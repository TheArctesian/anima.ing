use super::{Keys, Pairing, PgPool, Uuid, signed::key};
use std::time::Duration;

const FIRST: Option<&str> = Some("081804");
const NEXT: Option<&str> = Some("050471");
const LAST: Option<&str> = Some("272560");

impl Pairing {
    pub(super) async fn change(&self, sql: &str) {
        sqlx::query(sql).execute(&self.pool).await.unwrap();
    }

    pub(super) async fn ready(&self) -> Vec<i32> {
        sqlx::query_scalar("SELECT generation FROM pairing_lab.ready")
            .fetch_all(&self.pool)
            .await
            .unwrap()
    }
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2g_only_one_replacement_survives_racing_source_requests(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let mut keys = Keys::ephemeral();
    let first = lab.prepare(&keys).await;
    assert!(!lab.request(1).await);
    keys.owner = key();
    let stale = lab.prepare(&keys).await;
    assert_eq!(lab.decide(actor, &first, FIRST).await, Some(1));
    assert!(lab.request(1).await);
    assert_eq!(lab.ready().await, [1]);
    lab.change("UPDATE pairing_lab.subject SET tick=2").await;
    assert_eq!(lab.decide(actor, &stale, NEXT).await, None);
    let one = lab.prepare(&keys).await;
    keys.owner = key();
    let two = lab.prepare(&keys).await;
    assert_eq!(lab.decide(actor, &one, FIRST).await, None);
    let (a, b, _) = tokio::join!(
        lab.decide(actor, &one, NEXT),
        lab.decide(actor, &two, NEXT),
        lab.request(1)
    );
    let (winner, loser) = match (a, b) {
        (Some(2), None) => (&one, &two),
        (None, Some(2)) => (&two, &one),
        other => panic!("unexpected pairing results {other:?}"),
    };
    assert_eq!(lab.ready().await, Vec::<i32>::new());
    assert!(!lab.request(1).await);
    assert!(lab.request(2).await);
    assert_eq!(lab.ready().await, [2]);
    // An unused third time step isolates a stale predecessor from factor reuse.
    lab.change("UPDATE pairing_lab.subject SET tick=32").await;
    assert_eq!(lab.decide(actor, loser, Some("266759")).await, None);
    lab.change("UPDATE pairing_lab.subject SET tick=303").await;
    assert_eq!(lab.decide(actor, &first, None).await, None);
    assert_eq!(lab.decide(actor, loser, None).await, None);
    assert_eq!(lab.decide(actor, winner, None).await, Some(2));
    assert_eq!(lab.decide(&lab.lab.second, winner, None).await, None);
    assert_eq!(lab.decide(actor, winner, LAST).await, None);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2g_exact_signed_approval_and_current_enrollment_required(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let mut keys = Keys::ephemeral();
    let proposal = lab.prepare(&keys).await;
    let mut invalid = proposal.clone();
    invalid.proof.possession[0] ^= 1;
    assert_eq!(lab.decide(actor, &invalid, FIRST).await, None);
    let mut changed = proposal.proposal.clone();
    changed.nonce[0] ^= 1;
    assert_eq!(
        lab.decide(actor, &lab.trust.sign(changed, &keys), FIRST)
            .await,
        None
    );
    let mut wrong = proposal.proposal.clone();
    wrong.sessions.operator = Uuid::now_v7();
    assert_eq!(
        lab.decide(actor, &lab.trust.sign(wrong, &keys), FIRST)
            .await,
        None
    );
    assert_eq!(lab.decide(&lab.lab.second, &proposal, FIRST).await, None);
    assert_eq!(lab.decide(&lab.lab.linked, &proposal, FIRST).await, None);
    assert_eq!(lab.decide(actor, &proposal, None).await, None);
    assert_eq!(lab.decide(actor, &proposal, FIRST).await, Some(1));
    lab.change("UPDATE pairing_lab.subject SET tick=2").await;
    let reused = lab.prepare(&keys).await;
    assert_eq!(lab.decide(actor, &reused, NEXT).await, None);
    assert!(lab.request(1).await);
    keys.owner = key();
    let pending = lab.prepare(&keys).await;
    lab.change("UPDATE pairing_lab.subject SET enrollment=gen_random_uuid()")
        .await;
    assert_eq!(lab.ready().await, Vec::<i32>::new());
    assert_eq!(lab.decide(actor, &pending, NEXT).await, None);
    assert_eq!(lab.decide(actor, &proposal, None).await, None);
    let fresh = lab.prepare(&keys).await;
    assert_eq!(lab.decide(actor, &fresh, NEXT).await, Some(2));
    assert!(lab.request(2).await);
    lab.change("UPDATE pairing_lab.subject SET epoch=gen_random_uuid()")
        .await;
    assert_eq!(lab.ready().await, Vec::<i32>::new());
    assert!(!lab.request(2).await);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2g_expiry_is_checked_after_waiting_for_the_device_lock(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let keys = Keys::ephemeral();
    let stale = lab.prepare(&keys).await;
    let mut tx = lab.pool.begin().await.unwrap();
    sqlx::query("UPDATE pairing_lab.subject SET tick=300")
        .execute(&mut *tx)
        .await
        .unwrap();
    let release = async {
        while !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(
            SELECT FROM pg_locks WHERE NOT granted AND pg_backend_pid()=ANY(pg_blocking_pids(pid)))",
        )
        .fetch_one(&mut *tx)
        .await
        .unwrap()
        {
            tokio::task::yield_now().await;
        }
        tx.commit().await.unwrap();
    };
    let (result, wait) = tokio::join!(
        lab.decide(actor, &stale, LAST),
        tokio::time::timeout(Duration::from_secs(8), release)
    );
    wait.unwrap();
    assert_eq!(result, None);
    let fresh = lab.prepare(&keys).await;
    assert_eq!(lab.decide(actor, &fresh, LAST).await, Some(1));
}
