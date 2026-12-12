//! Exact applied source uses a typed read and does not mix in queued source metadata.

use super::{APPLICATION, APPLIED, DEVICE, FakeHub, anima, data, json};

#[tokio::test]
async fn h87_cli_applied_source_reads_only_the_exact_application_and_device() {
    let hub = FakeHub::start().await;
    let applied = json!({"commit":APPLIED,"settledAt":"2026-12-12T08:40:00Z"});
    hub.answer(
        "ApplicationAppliedSourceRead",
        data(json!({"applicationAppliedSource":applied})),
    )
    .answer(
        "ApplicationAppliedSourceRead",
        data(json!({"applicationAppliedSource":null})),
    );
    let run = anima(
        &hub,
        &[
            "containers",
            "apply-source",
            APPLICATION,
            "--device",
            DEVICE,
            "--json",
        ],
    )
    .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json(), applied);
    let unavailable = anima(
        &hub,
        &[
            "containers",
            "apply-source",
            APPLICATION,
            "--device",
            DEVICE,
        ],
    )
    .await;
    assert_eq!(unavailable.code, 0, "{unavailable:?}");
    assert!(
        unavailable.stdout.contains("Unavailable"),
        "{unavailable:?}"
    );
    let sent = hub.seen();
    assert_eq!(sent.len(), 2);
    for read in sent {
        assert_eq!(read.operation, "ApplicationAppliedSourceRead");
        assert_eq!(
            read.variables,
            json!({"applicationId":APPLICATION,"deviceId":DEVICE})
        );
        assert!(read.query.contains(
            "applicationAppliedSource(applicationId: $applicationId, deviceId: $deviceId)"
        ));
        assert!(!read.query.contains("applicationSource("));
    }
}

#[tokio::test]
async fn h87_cli_applied_source_refuses_aliases_and_does_not_retry_a_denial_as_queued_source() {
    let hub = FakeHub::start().await;
    let invalid = anima(
        &hub,
        &[
            "containers",
            "apply-source",
            APPLICATION,
            "--device",
            "other-machine",
        ],
    )
    .await;
    assert_ne!(invalid.code, 0, "{invalid:?}");
    assert!(invalid.stderr.contains("exact machine UUID"), "{invalid:?}");
    assert!(hub.seen().is_empty());

    hub.answer(
        "ApplicationAppliedSourceRead",
        json!({"errors":[{"message":"Access refused.","extensions":{"code":"FORBIDDEN"}}]}),
    );
    let denied = anima(
        &hub,
        &[
            "containers",
            "apply-source",
            APPLICATION,
            "--device",
            DEVICE,
        ],
    )
    .await;
    assert_ne!(denied.code, 0, "{denied:?}");
    let sent = hub.seen();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].operation, "ApplicationAppliedSourceRead");
}
