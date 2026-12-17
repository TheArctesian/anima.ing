//! Exact applied source uses a typed read and does not mix in queued source metadata.

use super::{API_KEY, APPLICATION, APPLIED, DEVICE, Desk, FakeHub, anima, data, hub, json};
use crate::mcp::session::after_sign_in;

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
        &format!("apply-source {APPLICATION} --device {DEVICE} --json"),
    )
    .await;
    assert_eq!(run.succeeds().json(), applied);
    let unavailable = anima(
        &hub,
        &format!("apply-source {APPLICATION} --device {DEVICE}"),
    )
    .await;
    unavailable.succeeds().prints(&["Unavailable"]);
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
        &format!("apply-source {APPLICATION} --device other-machine"),
    )
    .await;
    assert_ne!(invalid.code, 0, "{invalid:?}");
    invalid.says("exact machine UUID");
    assert!(hub.seen().is_empty());

    hub.answer(
        "ApplicationAppliedSourceRead",
        json!({"errors":[{"message":"Access refused.","extensions":{"code":"FORBIDDEN"}}]}),
    );
    let denied = anima(
        &hub,
        &format!("apply-source {APPLICATION} --device {DEVICE}"),
    )
    .await;
    assert_ne!(denied.code, 0, "{denied:?}");
    let sent = hub.seen();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].operation, "ApplicationAppliedSourceRead");
}

#[tokio::test]
async fn h87_mcp_applied_source_keeps_exact_scope_null_and_denial() {
    let hub = hub().await;
    let applied = json!({"commit":APPLIED,"settledAt":"2026-12-12T08:40:00Z"});
    hub.answer(
        "ApplicationAppliedSourceRead",
        data(json!({"applicationAppliedSource":applied})),
    )
    .answer(
        "ApplicationAppliedSourceRead",
        data(json!({"applicationAppliedSource":null})),
    )
    .answer(
        "ApplicationAppliedSourceRead",
        json!({"errors":[{"message":"Access refused.","extensions":{"code":"FORBIDDEN"}}]}),
    );
    let mut session = Desk::new().open(&hub, API_KEY, &[]).await;
    let args = json!({"application_id":APPLICATION,"device_id":DEVICE});
    let available = session.tool("anima_application_source", args.clone()).await;
    assert_eq!(available, json!({"appliedSource":applied}));
    let unavailable = session.tool("anima_application_source", args.clone()).await;
    assert_eq!(unavailable, json!({"appliedSource":null}));
    session.refused("anima_application_source", args).await;
    session
        .refused(
            "anima_application_source",
            json!({"application_id":APPLICATION,"device_id":"alias"}),
        )
        .await;
    session.end(API_KEY).await;
    let reads = after_sign_in(&hub);
    assert_eq!(reads.len(), 3);
    for read in reads {
        assert_eq!(read.operation, "ApplicationAppliedSourceRead");
        assert_eq!(
            read.variables,
            json!({"applicationId":APPLICATION,"deviceId":DEVICE})
        );
    }
}
