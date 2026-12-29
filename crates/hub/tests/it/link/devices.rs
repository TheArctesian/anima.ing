//! `linkDevices` and `revokeLinkDevice` through the hub (LNK-004, LOG-005).

use serde_json::{Value, json};
use sqlx::PgPool;

use super::control::{FakeLink, KEY, api_key, code, data, hub_over, ok, one_device, written};

const DEVICES: &str =
    "{ linkDevices { key fingerprint name address path relay expiresAt streams } }";
pub const REVOKE: &str = "mutation($k: String!) { revokeLinkDevice(key: $k) }";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn lnk_004_link_devices_lists_each_device_with_its_path_and_expiry(pool: PgPool) {
    let link = FakeLink::start(|_| one_device());
    let (hub, token) = hub_over(&pool, &link).await;

    let listed = data(&hub, &token, DEVICES, json!({})).await;
    assert_eq!(
        listed["linkDevices"],
        json!([{
            "key": KEY, "fingerprint": "1a2b3c4d", "name": "laptop",
            "address": "fd41:4e49:4d41::7", "path": "RELAYED", "relay": "derp-ams",
            "expiresAt": "2030-08-03T12:00:00+00:00", "streams": 2,
        }])
    );
    // A read key may list the devices, as it may read the VPN.
    let read = api_key(&hub, &token, "READ").await;
    let response = hub.post(Some(&read), DEVICES, json!({})).await;
    assert!(response["errors"].is_null(), "{response}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn lnk_019_link_devices_gives_the_bytes_and_the_last_handshake_or_null(pool: PgPool) {
    const COUNTERS: &str = "{ linkDevices { sentBytes receivedBytes lastHandshake } }";
    let link = FakeLink::start(|_| {
        let mut listed: Value = serde_json::from_str(one_device().trim()).unwrap();
        let counted = listed["result"][0].clone();
        let device = listed["result"][0].as_object_mut().unwrap();
        device.insert("sent".into(), json!(5_000_000_000_u64));
        device.insert("received".into(), json!(1200));
        device.insert("handshake".into(), json!("2030-05-06T07:08:09Z"));
        listed["result"] = json!([listed["result"][0].clone(), counted]);
        format!("{listed}\n")
    });
    let (hub, token) = hub_over(&pool, &link).await;

    let listed = data(&hub, &token, COUNTERS, json!({})).await;
    assert_eq!(
        listed["linkDevices"],
        json!([
            {
                "sentBytes": 5_000_000_000.0, "receivedBytes": 1200.0,
                "lastHandshake": "2030-05-06T07:08:09+00:00",
            },
            // An older link gives none of the three.
            { "sentBytes": null, "receivedBytes": null, "lastHandshake": null },
        ])
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn lnk_004_revoke_link_device_closes_the_streams_and_writes_an_audit_entry(pool: PgPool) {
    let link = FakeLink::start(|request| match request["verb"].as_str() {
        Some("devices.revoke") => ok(&json!({ "streamsClosed": 3 })),
        _ => one_device(),
    });
    let (hub, token) = hub_over(&pool, &link).await;

    let revoked = data(&hub, &token, REVOKE, json!({ "k": KEY })).await;

    assert_eq!(revoked["revokeLinkDevice"], 3);
    assert_eq!(
        link.changes(),
        [json!({ "verb": "devices.revoke", "args": { "key": KEY } })]
    );
    let stored = written(&pool).await;
    assert!(stored.contains(r#""device": "laptop""#), "{stored}");
    assert!(stored.contains(r#""fingerprint": "1a2b3c4d""#), "{stored}");
    assert!(stored.contains("link delete"), "{stored}");
    assert!(stored.contains("access Revoked the device laptop (1a2b3c4d) from the link."));
    assert!(!stored.contains(KEY), "{stored}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn lnk_004_a_key_the_link_does_not_list_is_not_found_and_nothing_is_sent(pool: PgPool) {
    let link = FakeLink::start(|_| one_device());
    let (hub, token) = hub_over(&pool, &link).await;
    let before = written(&pool).await;

    let response = hub
        .post(Some(&token), REVOKE, json!({ "k": "nodekey:00" }))
        .await;

    assert_eq!(code(&response), "NOT_FOUND", "{response}");
    assert_eq!(link.changes(), Vec::<Value>::new());
    assert_eq!(written(&pool).await, before);
}

const APPS: &str = "mutation($key: String!, $action: String!) { androidApplications(key: $key, action: $action) { active running alpineEnabled installed bundled paused } }";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn m6_remote_commands_check_permissions_and_audit_without_keys(pool: PgPool) {
    let link = FakeLink::start(|request| match request["verb"].as_str() {
        Some("android.apps") => ok(
            &json!({"active":"valkey","running":["valkey","caddy"],"installed":["valkey","caddy"],"bundled":["valkey","caddy"],"paused":false}),
        ),
        _ => one_device(),
    });
    let (hub, token) = hub_over(&pool, &link).await;
    let read = api_key(&hub, &token, "READ").await;
    let deploy = json!({"key":KEY,"action":"deploy-caddy"});
    let denied = hub.post(Some(&read), APPS, deploy.clone()).await;
    assert_eq!(code(&denied), "FORBIDDEN");
    let invalid = hub
        .post(
            Some(&token),
            APPS,
            json!({"key":KEY,"action":"remove-caddy"}),
        )
        .await;
    assert_eq!(code(&invalid), "VALIDATION");
    assert_eq!(link.changes(), [] as [serde_json::Value; 0]);
    let state = data(&hub, &token, APPS, deploy.clone()).await;
    assert!(state["androidApplications"]["alpineEnabled"].is_null());
    assert_eq!(state["androidApplications"]["active"], "valkey");
    assert_eq!(
        state["androidApplications"]["running"],
        json!(["valkey", "caddy"])
    );
    assert_eq!(
        link.changes(),
        [json!({"verb":"android.apps","args":deploy})]
    );
    let stored = written(&pool).await;
    assert!(stored.contains("deploy-caddy"));
    assert!(!stored.contains(KEY));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn m6_alpine_requires_operator_and_audits_both_changes(pool: PgPool) {
    let link = FakeLink::start(|request| match request["verb"].as_str() {
        Some("android.apps") => ok(&json!({
            "active":"caddy", "running":["caddy"], "installed":["caddy"], "bundled":["caddy"],
            "paused":false, "alpineEnabled":request["args"]["action"] == "start-alpine"
        })),
        _ => one_device(),
    });
    let (hub, token) = hub_over(&pool, &link).await;
    let read = api_key(&hub, &token, "READ").await;
    for (action, enabled) in [("start-alpine", true), ("stop-alpine", false)] {
        let args = json!({"key":KEY,"action":action});
        let denied = hub.post(Some(&read), APPS, args.clone()).await;
        assert_eq!(code(&denied), "FORBIDDEN");
        let result = data(&hub, &token, APPS, args).await;
        assert_eq!(result["androidApplications"]["alpineEnabled"], enabled);
        assert_eq!(result["androidApplications"]["running"], json!(["caddy"]));
    }
    assert_eq!(link.changes().len(), 2);
    let stored = written(&pool).await;
    assert!(stored.contains("start-alpine") && stored.contains("stop-alpine"));
    assert!(!stored.contains(KEY));
}

const JOBS: &str = "mutation($key:String!, $action:String!, $job:AlpineJobInput) { androidApplications(key:$key, action:$action, job:$job) { jobs { id steps state completed output } running } }";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn m6_pipeline_guard_and_audit(pool: PgPool) {
    let link = FakeLink::start(|request| match request["verb"].as_str() {
        Some("android.apps") => {
            ok(&json!({"active":"","installed":[],"bundled":[],"paused":false,"jobs":[]}))
        }
        _ => one_device(),
    });
    let (hub, token) = hub_over(&pool, &link).await;
    let read = api_key(&hub, &token, "READ").await;
    let mut args = json!({"key":KEY,"action":"submit-job","job":{"id":"ba4acbd9-23fe-4c99-9ae2-c92550875988","steps":["sort"],"input":"private-payload"}});
    assert_eq!(
        code(&hub.post(Some(&read), JOBS, args.clone()).await),
        "FORBIDDEN"
    );
    for steps in [json!([]), json!(["sh"]), json!(vec!["sort"; 17])] {
        let mut invalid = args.clone();
        invalid["job"]["steps"] = steps;
        assert_eq!(
            code(&hub.post(Some(&token), JOBS, invalid).await),
            "VALIDATION"
        );
    }
    assert_eq!(link.changes(), [] as [serde_json::Value; 0]);
    data(&hub, &token, JOBS, args.clone()).await;
    args["action"] = json!("cancel-job");
    args["job"]["steps"] = json!([]);
    args["job"]["input"] = json!("");
    data(&hub, &token, JOBS, args).await;
    let audit = written(&pool).await;
    assert!(
        audit.contains("submit-job")
            && audit.contains("cancel-job")
            && !audit.contains("private-payload")
    );
}
