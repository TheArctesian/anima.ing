//! H160. A request ID belongs to Hosting. Its job ID identifies the Compose apply.
use super::{RealHub, Session, Value, json, refused, text};

pub(super) const TOOL: &str = "anima_application_apply_status";

pub(super) fn args(id: &str) -> [&str; 6] {
    ["containers", "apply-status", id, "--checks", "2", "--json"]
}

pub(super) async fn settled(
    (hub, token): (&RealHub, &str),
    session: &mut Session,
    receipt: &Value,
    health: &str,
) {
    let client = hub.anima().with("ANIMA_TOKEN", token);
    let id = text(receipt, "jobId");
    let cli = client.run(&args(id)).await;
    assert_eq!(cli.code, 0, "{cli:?}");
    // A done apply can no longer be cancelled (H322); its time is the hub's.
    let queued_at = cli.json()["queuedAt"].clone();
    assert!(queued_at.is_string(), "{queued_at}");
    let expected = json!({
        "id":id, "applicationId":receipt["applicationId"], "deviceId":receipt["deviceId"],
        "state":"done", "reason":null, "health":health, "queuedAt":queued_at, "step":null,
        "cancellable":false, "cancel":null
    });
    assert_eq!(cli.json(), expected);
    let peer = session.call(TOOL, json!({"id":id, "checks":2})).await;
    assert_eq!(peer["structuredContent"], json!({"apply":expected}));

    let request = text(receipt, "id");
    assert_ne!(id, request);
    let wrong = client.run(&args(request)).await;
    assert_ne!(wrong.code, 0);
    assert_eq!(wrong.stdout, "");
    let error: Value = serde_json::from_str(&wrong.stderr).unwrap();
    assert_eq!(error["error"]["code"], "NOT_FOUND");
    let rejected = session.call(TOOL, json!({"id":request, "checks":2})).await;
    assert!(refused(&rejected).contains("No Compose apply"));
    assert!(rejected.get("structuredContent").is_none());
}
