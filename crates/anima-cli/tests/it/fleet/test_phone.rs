//! Test-phone enrollment asks for confirmation before calling the Hub.

use serde_json::json;

use crate::kit::{
    Anima,
    fake_hub::{FakeHub, data},
};

#[tokio::test]
async fn test_phone_enrollment_discloses_cleanup_and_requires_exact_confirmation() {
    let hub = FakeHub::start().await;
    let cli = Anima::new().with("ANIMA_TOKEN", "test-phone-operator");
    let help = cli.run(&["device", "test-phone", "enroll", "--help"]).await;
    assert_eq!(help.code, 0, "{help:?}");
    let help = help.stdout.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(help.contains("A lease may install apps and create files on this test phone."));
    assert!(help.contains("Returning it removes the apps and files added by that lease."));

    let node = "0190a000-0000-7000-8000-000000000021";
    let selection = "0190a000-0000-7000-8000-000000000022";
    let request = "0190a000-0000-7000-8000-000000000023";
    let mut args = vec![
        "device",
        "test-phone",
        "enroll",
        "--hub",
        &hub.origin,
        "--node",
        node,
        "--selection",
        selection,
        "--request-id",
        request,
    ];
    let refused = cli.run(&args).await;
    assert_ne!(refused.code, 0, "{refused:?}");
    assert!(refused.stderr.contains("--yes"), "{refused:?}");
    assert_eq!(hub.seen().len(), 0, "nothing sent without a confirmation");

    hub.answer(
        "TestPhoneEnroll",
        data(json!({"enrollTestPhone": {"id": "phone", "nodeId": node, "platform": "ANDROID"}})),
    );
    args.push("--yes");
    let approved = cli.run(&args).await;
    assert_eq!(approved.code, 0, "{approved:?}");
    let seen = hub.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        seen[0].variables["input"],
        json!({"nodeId": node, "selection": selection, "requestId": request})
    );
}
