//! H184 model tests: a credential broader than the selected zone. The verifier's zone read succeeds
//! in each case, so that read cannot be the evidence of the scope. A narrow attestation of a
//! different credential cannot cover the credential that the Hub sealed.

use super::{
    PgPool,
    attestation::{
        ACCOUNT, DNS_EDIT, DNS_READ, Effect, Resource, Statement, Verifier, ZONE_ID, ZONE_READ,
        allow, bind,
    },
    challenged,
    checks::Refusal,
    enrolled, fixture,
    review::Mode,
    start,
};

const OTHER_ZONE: &str = "zone-42";

fn policies() -> Vec<(Vec<Statement>, Refusal)> {
    let reads = [ZONE_READ, DNS_READ];
    let here = || Resource::Zone(ZONE_ID.into());
    let account = || Resource::AccountZones(ACCOUNT.into());
    let denied = Statement {
        effect: Effect::Deny,
        permissions: reads.map(String::from).to_vec(),
        resources: vec![Resource::Zone(OTHER_ZONE.into())],
    };
    vec![
        (vec![allow(&reads, account())], Refusal::BroadResource),
        (
            vec![allow(&reads, Resource::Everything)],
            Refusal::BroadResource,
        ),
        (
            vec![
                allow(&reads, here()),
                allow(&reads, Resource::Zone(OTHER_ZONE.into())),
            ],
            Refusal::BroadResource,
        ),
        (
            vec![allow(&reads, account()), denied],
            Refusal::BroadResource,
        ),
        (
            vec![allow(&[ZONE_READ, DNS_READ, DNS_EDIT], here())],
            Refusal::ExtraPermission,
        ),
        // The resources of each statement come before the permissions of any statement.
        (
            vec![
                allow(&[ZONE_READ, DNS_EDIT], here()),
                allow(&reads, account()),
            ],
            Refusal::BroadResource,
        ),
    ]
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("provider_evidence"))
)]
async fn h184_an_account_wide_credential_is_refused_although_its_zone_read_succeeds(pool: PgPool) {
    let hub = fixture(&pool).await;
    let verifier = Verifier::new("verifier-1");
    let review = enrolled(&pool, &hub, Mode::Zone, &verifier).await;
    for (policy, reason) in policies() {
        let mut evidence = challenged(&review, &hub, 1, start()).await;
        assert!(evidence.zone_read);
        evidence.policy = Some(policy.clone());
        let answer = review.submit(&verifier.sign(&evidence), start()).await;
        assert_eq!(answer, Err(reason), "{policy:?}");
    }
    assert_eq!(review.receipts(hub.connection_id).await, Vec::new());

    // The positive control: the same zone read with a policy for exactly the selected zone.
    let narrow = challenged(&review, &hub, 1, start()).await;
    let receipt = review
        .submit(&verifier.sign(&narrow), start())
        .await
        .unwrap();
    assert_eq!(
        review.receipts(hub.connection_id).await,
        vec![(receipt, true)]
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("provider_evidence"))
)]
async fn h184_a_narrow_attestation_of_another_credential_cannot_cover_the_staged_one(pool: PgPool) {
    let hub = fixture(&pool).await;
    let verifier = Verifier::new("verifier-1");
    let review = enrolled(&pool, &hub, Mode::Zone, &verifier).await;
    // The Hub sealed one credential, and the verifier read the policy of a different one.
    let mut evidence = challenged(&review, &hub, 1, start()).await;
    evidence.credential = Some(bind(evidence.challenge, "synthetic-narrow-token"));
    let answer = review.submit(&verifier.sign(&evidence), start()).await;
    assert_eq!(answer, Err(Refusal::CredentialMismatch));
    // The binding of the sealed credential under a different challenge does not bind this one.
    let other = challenged(&review, &hub, 1, start()).await;
    evidence.credential.clone_from(&other.credential);
    let answer = review.submit(&verifier.sign(&evidence), start()).await;
    assert_eq!(answer, Err(Refusal::CredentialMismatch));
    assert_eq!(review.receipts(hub.connection_id).await, Vec::new());
}
