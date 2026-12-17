//! CMD-020, CMD-021, CMD-024.

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};

const TOKEN: &str = "login-token-for-web-tests";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const WEB: &str = "0190a000-0000-7000-8009-000000000001";
const CHECK: &str = "0190a000-0000-7000-8003-000000000001";

fn web(pinned: Option<&str>) -> Value {
    json!({
        "id": WEB, "deviceId": DEVICE, "label": "Admin", "url": "https://nas.lan:8443/",
        "openIn": "ANIMA_TAB", "pinnedFingerprintSha256": pinned,
        "pinnedAt": pinned.map(|_| "2026-11-13T09:00:00+00:00"),
    })
}

#[tokio::test]
async fn cmd_020_web_list_prints_the_interfaces_and_names_the_suggestions() {
    let hub = FakeHub::start().await;
    hub.answer(
        "WebList",
        data(json!({ "device": { "id": DEVICE, "name": "nas",
            "webInterfaces": [web(Some("SHA256:pin"))],
            "webInterfaceSuggestions": [{ "checkId": CHECK, "url": "http://nas.lan/", "label": "nas.lan" }],
        }})),
    );
    let run = hub.operator(TOKEN).run(&format!("web list {DEVICE}")).await;
    run.succeeds();
    let row = run
        .stdout
        .lines()
        .find(|line| line.starts_with(WEB))
        .expect("a row");
    assert!(
        row.contains("Admin") && row.contains("ANIMA_TAB") && row.contains("SHA256:pin"),
        "{row}"
    );
    assert!(
        run.stderr
            .contains(&format!("anima web suggestion accept {CHECK}")),
        "{}",
        run.stderr
    );
    assert_eq!(hub.sent("WebList")["id"], DEVICE);

    let run = hub
        .operator(TOKEN)
        .run(&format!("web list {DEVICE} --json"))
        .await;
    assert_eq!(run.json()["webInterfaceSuggestions"][0]["checkId"], CHECK);
    assert_eq!(run.stderr, "");
}

#[tokio::test]
async fn cmd_020_web_create_and_update_send_the_input_flags() {
    let hub = FakeHub::start().await;
    hub.answer(
        "WebCreate",
        data(json!({ "createWebInterface": web(None) })),
    )
    .answer(
        "WebUpdate",
        data(json!({ "updateWebInterface": web(None) })),
    )
    .answer("WebCurrent", current_page());
    let run = hub
        .operator(TOKEN)
        .run(&format!(
            "web create {DEVICE} --url https://nas.lan:8443/ --label Admin --open-in system-browser"
        ))
        .await;
    run.succeeds();
    assert_eq!(
        hub.sent("WebCreate"),
        json!({ "deviceId": DEVICE, "input": {
            "url": "https://nas.lan:8443/", "label": "Admin", "openIn": "SYSTEM_BROWSER" } })
    );
    assert!(run.stdout.contains(WEB));

    let run = hub
        .operator(TOKEN)
        .run(&format!("web update {WEB} --url https://nas.lan/"))
        .await;
    run.succeeds();
    assert_eq!(
        hub.sent("WebUpdate"),
        json!({ "id": WEB, "input": {
            "url": "https://nas.lan/", "label": "Admin", "openIn": "ANIMA_TAB" } }),
        "the flags are laid over the current label and place to open"
    );
}

fn current_page() -> Value {
    data(json!({ "devices": {
        "edges": [{ "node": { "webInterfaces": [web(None)] } }],
        "pageInfo": { "hasNextPage": false, "endCursor": null },
    }}))
}

#[tokio::test]
async fn cmd_020_web_update_keeps_the_url_when_only_the_label_changes() {
    let hub = FakeHub::start().await;
    hub.answer("WebCurrent", current_page()).answer(
        "WebUpdate",
        data(json!({ "updateWebInterface": web(None) })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("web update {WEB} --label Console"))
        .await;
    run.succeeds();
    assert_eq!(
        hub.sent("WebUpdate")["input"],
        json!({ "url": "https://nas.lan:8443/", "label": "Console", "openIn": "ANIMA_TAB" })
    );

    let run = hub.operator(TOKEN).run(&format!("web update {WEB}")).await;
    assert_eq!(run.code, 2, "no flag is a usage error: {run:?}");
}

#[tokio::test]
async fn cmd_024_web_delete_needs_yes() {
    let hub = FakeHub::start().await;
    hub.answer("WebDelete", data(json!({ "deleteWebInterface": WEB })));
    let run = hub.operator(TOKEN).run(&format!("web delete {WEB}")).await;
    run.exits(2);
    assert_eq!(hub.operations(), Vec::<String>::new());

    let run = hub
        .operator(TOKEN)
        .run(&format!("web delete {WEB} --yes"))
        .await;
    run.succeeds();
    assert!(run.stdout.contains(WEB), "{}", run.stdout);
}

#[tokio::test]
async fn cmd_020_a_suggestion_is_accepted_or_dismissed_by_its_check() {
    let hub = FakeHub::start().await;
    hub.answer(
        "WebSuggestionAccept",
        data(json!({ "acceptWebInterfaceSuggestion": web(None) })),
    )
    .answer(
        "WebSuggestionDismiss",
        data(json!({ "dismissWebInterfaceSuggestion": CHECK })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("web suggestion accept {CHECK}"))
        .await;
    run.succeeds();
    assert_eq!(hub.sent("WebSuggestionAccept")["checkId"], CHECK);
    run.prints(&["https://nas.lan:8443/"]);

    let run = hub
        .operator(TOKEN)
        .run(&format!("web suggestion dismiss {CHECK}"))
        .await;
    run.succeeds();
    assert!(run.stdout.contains(CHECK), "{}", run.stdout);
}

#[tokio::test]
async fn wb_008_accept_certificate_pins_the_given_fingerprint_and_a_mismatch_is_exit_6() {
    let hub = FakeHub::start().await;
    hub.answer(
        "WebCertificateAccept",
        data(json!({ "acceptWebCertificate": web(Some("SHA256:pin")) })),
    );
    let run = hub
        .operator(TOKEN)
        .run(&format!("web accept-certificate {WEB} SHA256:pin"))
        .await;
    run.succeeds();
    run.prints(&["SHA256:pin"]);
    assert_eq!(
        hub.sent("WebCertificateAccept"),
        json!({ "id": WEB, "fingerprintSha256": "SHA256:pin" })
    );

    let refusing = FakeHub::start().await;
    refusing.answer(
        "WebCertificateAccept",
        refusal("CONFLICT", "The certificate changed."),
    );
    let run = refusing
        .operator(TOKEN)
        .run(&format!("web accept-certificate {WEB} SHA256:old"))
        .await;
    run.exits(6);

    let run = refusing
        .operator(TOKEN)
        .run(&format!("web accept-certificate {WEB}"))
        .await;
    assert_eq!(run.code, 2, "no fingerprint, no pin: {run:?}");
}
