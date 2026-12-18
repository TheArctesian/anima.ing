//! A2m. Keys for the two trusted sessions are independent of the candidate owner.
use super::{Action, Authorities, Keys, Pairing, PgPool, Uuid, signed::public};
use daemon_core::pairing::Fingerprints;

const FIRST: Option<&str> = Some("081804");
const NEXT: Option<&str> = Some("050471");

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2m_requires_two_independent_authorities_and_both_fingerprints(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let keys = Keys::ephemeral();
    let valid = lab.prepare(&keys).await;
    let p = &valid.proposal;
    let seen = Fingerprints::of(public(&lab.trust.hub), public(&keys.owner));
    let impostor = Authorities::provision();
    let other = impostor.confirm(p.clone(), &keys, (seen, seen));
    let mut machine = valid.clone();
    machine.proof.machine.signature = other.proof.machine.signature;
    let mut hub = valid.clone();
    hub.proof.hub.signature = other.proof.hub.signature;
    let mut wrong_role = valid.clone();
    wrong_role.proof.machine.signature = valid.proof.hub.signature;
    for invalid in [machine, hub, wrong_role] {
        assert_eq!(lab.decide(actor, &invalid, FIRST).await, None);
    }
    let mut bad_hub = seen;
    bad_hub.hub[0] ^= 1;
    let mut bad_owner = seen;
    bad_owner.owner[0] ^= 1;
    for comparison in [
        (bad_hub, seen),
        (seen, bad_hub),
        (bad_owner, seen),
        (seen, bad_owner),
    ] {
        let invalid = lab.trust.confirm(p.clone(), &keys, comparison);
        assert_eq!(lab.decide(actor, &invalid, FIRST).await, None);
    }
    assert_eq!(lab.decide(actor, &valid, FIRST).await, Some(1));
    assert_eq!(lab.decide(actor, &valid, FIRST).await, None);
    assert_eq!(lab.decide(actor, &valid, None).await, Some(1));
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2m_withdrawal_retires_readiness_and_competing_operations(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let keys = Keys::ephemeral();
    let pair = lab.prepare(&keys).await;
    assert_eq!(lab.decide(actor, &pair, FIRST).await, Some(1));
    assert!(lab.request(1).await);
    lab.change("UPDATE pairing_lab.subject SET tick=2").await;
    let next = Keys::ephemeral();
    let replace = lab.prepare(&next).await;
    let wrong = lab.proposal(&next, Some(Action::Withdraw)).await;
    assert_eq!(lab.decide(actor, &wrong, NEXT).await, None);
    let withdraw = lab.proposal(&keys, Some(Action::Withdraw)).await;
    assert_eq!(lab.decide(actor, &withdraw, NEXT).await, Some(1));
    lab.change("UPDATE pairing_lab.subject SET eligible=true")
        .await;
    assert_eq!(lab.decide(actor, &withdraw, NEXT).await, None);
    assert_eq!(lab.decide(actor, &replace, NEXT).await, None);
    assert_eq!(lab.decide(actor, &pair, None).await, None);
    assert_eq!(lab.ready().await, Vec::<i32>::new());
    assert!(!lab.request(1).await);
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2m_session_changes_and_uncertainty_require_new_reviews(pool: PgPool) {
    let mut lab = Pairing::new(pool).await;
    let actor = &lab.lab.browser;
    let keys = Keys::ephemeral();
    let stale = lab.prepare(&keys).await;
    lab.trust.session = Uuid::now_v7();
    assert_eq!(lab.decide(actor, &stale, FIRST).await, None);
    lab.trust.session = actor.token();
    let same = lab.prepare(&keys).await;
    assert_eq!(lab.decide(actor, &same, FIRST).await, None);
    lab.trust = Authorities::provision();
    let pair = lab.prepare(&keys).await;
    assert_eq!(lab.decide(actor, &pair, FIRST).await, Some(1));
    assert!(lab.request(1).await);
    lab.change("UPDATE pairing_lab.subject SET tick=2").await;
    let next = Keys::ephemeral();
    let pending = lab.prepare(&next).await;
    lab.change("UPDATE pairing_lab.subject SET eligible=false")
        .await;
    assert_eq!(lab.decide(actor, &pending, NEXT).await, None);
    lab.change("UPDATE pairing_lab.subject SET eligible=true")
        .await;
    assert_eq!(lab.decide(actor, &pending, NEXT).await, None);
    assert_eq!(lab.decide(actor, &pair, None).await, None);
    assert!(!lab.request(1).await);
    let historical = lab.proposal(&keys, Some(Action::Withdraw)).await;
    assert_eq!(lab.decide(actor, &historical, NEXT).await, None);
    let fresh = lab.prepare(&next).await;
    assert_eq!(lab.decide(actor, &fresh, NEXT).await, Some(2));
    assert_eq!(lab.ready().await, Vec::<i32>::new());
}

// Even matching stored and signed inputs cannot turn a missing or authority
// key into the preceding owner. Exercise the pure check without modifying DB rows.
#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a2m_rejects_invalid_predecessor_even_with_matching_signatures(pool: PgPool) {
    let lab = Pairing::new(pool).await;
    let keys = Keys::ephemeral();
    let mut p = lab.prepare(&keys).await.proposal;
    p.action = Action::Replace;
    p.subject.generation = 1;
    for invalid in [[0; 32], p.sessions.hub_key, p.sessions.administrator_key] {
        p.subject.previous = Some(invalid);
        let live = super::Current {
            subject: p.subject,
            sessions: p.sessions,
            pending_digest: p.digest(),
            valid_until: 300,
        };
        let approval = lab.trust.sign(p.clone(), &keys);
        assert!(!p.matches(Some(&live), &approval.proof, 0));
    }
}
