//! `anima device trust` against the scripted hub (SEC-006, SEC-007).

use serde_json::json;

use crate::kit::fake_hub::{FakeHub, data, refusal};

const TOKEN: &str = "login-token-for-device-trust-tests";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";

#[tokio::test]
async fn sec_006_accept_host_key_sends_the_fingerprint_and_prints_what_was_accepted() {
    let hub = FakeHub::start().await;
    hub.answer(
        "HostKeyAccept",
        data(json!({ "acceptHostKey": { "algorithm": "ssh-ed25519",
            "fingerprintSha256": "SHA256:abc", "firstSeenAt": "2026-11-13T09:00:00+00:00" } })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("device trust accept-host-key {DEVICE} SHA256:abc"))
        .await;
    run.succeeds();
    assert!(run.stdout.contains("SHA256:abc") && run.stdout.contains("ssh-ed25519"));
    let seen = hub.seen();
    assert_eq!(
        seen[0].variables,
        json!({ "deviceId": DEVICE, "fingerprintSha256": "SHA256:abc" })
    );
}

#[tokio::test]
async fn sec_006_nothing_is_accepted_without_a_fingerprint() {
    let hub = FakeHub::start().await;
    for line in [
        format!("device trust accept-host-key {DEVICE}"),
        format!("device trust accept-certificate {DEVICE} ''"),
    ] {
        hub.operator(TOKEN).run(&line).await.exits(2);
    }
    assert!(
        hub.operations().is_empty(),
        "no request without a fingerprint"
    );
}

#[tokio::test]
async fn sec_007_a_fingerprint_the_hub_did_not_see_is_conflict_exit_6() {
    let hub = FakeHub::start().await;
    hub.answer(
        "CertificateAccept",
        refusal("CONFLICT", "That is not the certificate the hub saw."),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "device trust accept-certificate {DEVICE} SHA256:other"
        ))
        .await;
    run.exits(6);
    run.says("not the certificate the hub saw");
}

#[tokio::test]
async fn vnc_acceptance_uses_the_vnc_mutation_and_exact_fingerprint() {
    let hub = FakeHub::start().await;
    hub.answer(
        "VncCertificateAccept",
        data(json!({"acceptVncServerCertificate": {
            "fingerprintSha256": "aa:bb", "subject": "CN=synthetic-vnc",
            "notAfter": null, "firstSeenAt": "2026-11-24T09:00:00+00:00"
        }})),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "device trust accept-certificate {DEVICE} aa:bb --protocol vnc"
        ))
        .await;
    run.succeeds();
    run.prints(&["aa:bb"]);
    let seen = hub.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        seen[0].variables,
        json!({"deviceId": DEVICE, "fingerprintSha256": "aa:bb"})
    );
}
