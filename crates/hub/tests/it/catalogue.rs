//! The catalogue through the hub's router (tasks H38 and H60, R-234): a refusal reaches no machine.
//! The hardware profiles of Anima OS through the same router (AOS-051).

mod updates;

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::hub::{Hub, set_operator, start};

const LIST: &str = "{ catalogueEntries { id kind class tier version tags marks digests lastMachineTest \
        install { refusal reason needsOpenToNetwork } } }";
const SHOW: &str = "query($id: String!) { catalogueEntry(id: $id) { id composeFile \
    environmentVariables install { refusal reason needsOpenToNetwork } } }";
const INSTALL: &str = "mutation($entry: String!, $device: ID!, $digest: String) { \
    installCatalogueEntry(entryId: $entry, deviceId: $device, digest: $digest) { refusal reason } }";
const PARTS: &str = "query($id: String!) { catalogueEntry(id: $id) { class tier \
    origin { publisher read } reviewedBy reviewedOn streams { port protocols } \
    optionalParts { kind path on needsMachineSetting } digests } }";
const PLACEMENT: &str = "query($id: String!) { catalogueEntry(id: $id) { \
    needs { memoryMib diskGib gpu gpuMemoryMib } paidHosting { license allowed note read } \
    signIn { kind variable service note } } }";
const PROFILES: &str = "{ hardwareProfiles { name vendor pciVendor firmware graphicsPackages \
    reviewed notice } }";
const CREATE_KEY: &str =
    "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";

async fn signed_in(pool: &PgPool) -> (Hub, String) {
    set_operator(pool).await;
    let hub = Hub::new(pool, start());
    let token = hub.token().await;
    (hub, token)
}

async fn key(hub: &Hub, token: &str, scope: &str) -> String {
    let input = json!({ "name": format!("agent-{scope}"), "scope": scope, "madeFor": "AGENT",
        "expiresAt": start() + chrono::TimeDelta::days(30) });
    let made = hub
        .post(Some(token), CREATE_KEY, json!({ "input": input }))
        .await;
    made["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("a key")
        .to_owned()
}

fn install(entry: &str, device: &str) -> Value {
    json!({ "entry": entry, "device": device })
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h38_the_hub_lists_and_describes_the_entries_that_pass_the_static_test(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let answer = hub.post(Some(&token), LIST, json!({})).await;
    let entries = answer["data"]["catalogueEntries"]
        .as_array()
        .expect("a list");
    let ids: Vec<&str> = entries
        .iter()
        .filter_map(|entry| entry["id"].as_str())
        .collect();
    assert!(ids.contains(&"postgresql"), "{answer}");
    assert!(!ids.contains(&"pihole"), "{answer}");
    let postgres = entries
        .iter()
        .find(|entry| entry["id"] == "postgresql")
        .unwrap();
    assert!(
        postgres["version"]
            .as_str()
            .is_some_and(|version| !version.is_empty())
    );
    assert!(
        postgres["tags"]
            .as_array()
            .is_some_and(|tags| !tags.is_empty())
    );
    assert!(postgres["marks"].is_array());
    assert!(
        postgres["digests"][0]
            .as_str()
            .is_some_and(|digest| digest.starts_with("sha256:"))
    );
    assert!(
        postgres["install"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("task H6"))
    );
    assert_eq!(postgres["install"]["needsOpenToNetwork"], false);
    for entry in entries {
        assert_eq!(entry["lastMachineTest"], Value::Null, "{entry}");
        // A login token is not the Anima app in a browser (SF-252).
        let refusal = if entry["class"] == "SHELL" {
            json!("SHELL_NEEDS_PERSON")
        } else if entry["tier"] == "GENERATED" {
            json!("GENERATED_NOT_TESTED")
        } else if entry["kind"] == "DATABASE" {
            json!("INSTALL_NOT_BUILT")
        } else {
            Value::Null
        };
        assert_eq!(entry["install"]["refusal"], refusal, "{entry}");
    }

    let answer = hub
        .post(Some(&token), SHOW, json!({ "id": "postgresql" }))
        .await;
    let entry = &answer["data"]["catalogueEntry"];
    assert_eq!(entry["environmentVariables"], json!(["POSTGRES_PASSWORD"]));
    assert!(entry["composeFile"].as_str().unwrap().contains("expose:"));
    assert!(
        entry["install"]["reason"]
            .as_str()
            .unwrap()
            .contains("task H6")
    );
    let answer = hub
        .post(Some(&token), SHOW, json!({ "id": "pihole" }))
        .await;
    assert_eq!(answer["data"]["catalogueEntry"], Value::Null, "{answer}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_234_a_write_key_asks_for_an_install_and_gets_the_fixed_refusal(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let write = key(&hub, &token, "WRITE").await;
    let answer = hub
        .post(Some(&write), INSTALL, install("postgresql", DEVICE))
        .await;
    let refused = &answer["data"]["installCatalogueEntry"];
    assert_eq!(refused["refusal"], "INSTALL_NOT_BUILT", "{answer}");
    let answer = hub
        .post(Some(&write), INSTALL, install("pihole", DEVICE))
        .await;
    assert_eq!(
        answer["data"]["installCatalogueEntry"]["refusal"],
        "NOT_LISTED"
    );
    // An entry that no refusal stops is queued only for an operator session (task H60).
    let answer = hub
        .post(Some(&write), INSTALL, install("vaultwarden", DEVICE))
        .await;
    assert_eq!(
        answer["errors"][0]["extensions"]["code"], "FORBIDDEN",
        "{answer}"
    );
    let answer = hub
        .post(Some(&token), INSTALL, install("postgresql", "not-an-id"))
        .await;
    assert_eq!(
        answer["errors"][0]["extensions"]["code"], "VALIDATION",
        "{answer}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h38_a_read_key_lists_but_does_not_ask_for_an_install(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let read = key(&hub, &token, "READ").await;
    let answer = hub.post(Some(&read), LIST, json!({})).await;
    assert!(answer["data"]["catalogueEntries"].is_array(), "{answer}");
    let answer = hub
        .post(Some(&read), INSTALL, install("postgresql", DEVICE))
        .await;
    assert_eq!(answer["data"], Value::Null, "{answer}");
    assert_eq!(answer["errors"][0]["extensions"]["code"], "FORBIDDEN");
    let answer = hub.post(None, LIST, json!({})).await;
    assert_eq!(answer["errors"][0]["extensions"]["code"], "UNAUTHENTICATED");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h39_an_entry_gives_its_class_tier_streams_and_optional_parts(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let answer = hub
        .post(Some(&token), PARTS, json!({ "id": "jellyfin" }))
        .await;
    let jellyfin = &answer["data"]["catalogueEntry"];
    assert_eq!(jellyfin["class"], "APPLICATION", "{answer}");
    assert_eq!(jellyfin["tier"], "GENERATED");
    assert_eq!(jellyfin["origin"]["publisher"], "LinuxServer.io");
    // No person has reviewed the ten generated entries yet (SF-255).
    assert_eq!(jellyfin["reviewedBy"], Value::Null, "{answer}");
    assert_eq!(jellyfin["reviewedOn"], Value::Null);
    assert_eq!(
        jellyfin["optionalParts"],
        json!([{ "kind": "DEVICE", "path": "/dev/dri", "on": false,
            "needsMachineSetting": true }])
    );
    let answer = hub
        .post(Some(&token), PARTS, json!({ "id": "qbittorrent" }))
        .await;
    let streams = &answer["data"]["catalogueEntry"]["streams"];
    assert!(
        streams
            .as_array()
            .is_some_and(|all| all.iter().any(|stream| stream["port"] == 6881)),
        "{answer}"
    );
    let answer = hub
        .post(Some(&token), PARTS, json!({ "id": "postgresql" }))
        .await;
    let postgresql = &answer["data"]["catalogueEntry"];
    assert_eq!(postgresql["tier"], "TESTED", "{answer}");
    assert_eq!(postgresql["origin"], Value::Null);
    assert_eq!(postgresql["reviewedBy"], Value::Null);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn sf_revlsform_a_login_token_and_a_key_install_no_shell_and_no_untested_entry(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let agent = key(&hub, &token, "WRITE").await;
    for (entry, refusal) in [
        ("code-server", "SHELL_NEEDS_PERSON"),
        ("radarr", "GENERATED_NOT_TESTED"),
    ] {
        let answer = hub.post(Some(&token), PARTS, json!({ "id": entry })).await;
        let digest = answer["data"]["catalogueEntry"]["digests"][0].clone();
        let named = json!({ "entry": entry, "device": DEVICE, "digest": digest });
        for (holder, bearer) in [("login token", &token), ("API key", &agent)] {
            let answer = hub.post(Some(bearer), INSTALL, named.clone()).await;
            assert_eq!(
                answer["data"]["installCatalogueEntry"]["refusal"], refusal,
                "{holder} {entry}: {answer}"
            );
        }
    }
    let reason = hub
        .post(Some(&token), INSTALL, install("code-server", DEVICE))
        .await;
    let reason = reason["data"]["installCatalogueEntry"]["reason"].clone();
    assert!(
        reason
            .as_str()
            .is_some_and(|text| text.contains("Anima app in a web browser")),
        "{reason}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn aos_051_a_read_key_lists_the_three_hardware_profiles_with_their_facts(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let read = key(&hub, &token, "READ").await;
    let answer = hub.post(Some(&read), PROFILES, json!({})).await;
    let profiles = answer["data"]["hardwareProfiles"]
        .as_array()
        .expect("a list");
    let facts: Vec<Value> = profiles
        .iter()
        .map(|profile| {
            json!([
                profile["name"],
                profile["vendor"],
                profile["pciVendor"],
                profile["firmware"],
                profile["graphicsPackages"],
                profile["reviewed"]
            ])
        })
        .collect();
    assert_eq!(
        facts,
        [
            json!(["amd", "AMD", "0x1002", ["amdgpu", "radeon"], [], true]),
            json!([
                "intel",
                "Intel",
                "0x8086",
                ["i915", "xe"],
                ["intel-media-driver"],
                true
            ]),
            json!(["nvidia", "NVIDIA", "0x10de", ["nvidia"], [], true]),
        ],
        "{answer}"
    );
    for profile in profiles {
        let notice = profile["notice"].as_str().unwrap_or_default();
        assert!(notice.starts_with("For Anima OS only."), "{profile}");
    }
    let answer = hub.post(None, PROFILES, json!({})).await;
    assert_eq!(answer["errors"][0]["extensions"]["code"], "UNAUTHENTICATED");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_058_059_072_an_entry_gives_its_needs_its_licence_and_its_sign_in(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let answer = hub
        .post(Some(&token), PLACEMENT, json!({ "id": "dawarich" }))
        .await;
    let dawarich = &answer["data"]["catalogueEntry"];
    assert_eq!(
        dawarich["needs"],
        json!({ "memoryMib": 2048, "diskGib": null, "gpu": "NONE", "gpuMemoryMib": null }),
        "{answer}"
    );
    assert_eq!(dawarich["paidHosting"]["license"], "AGPL-3.0");
    assert_eq!(dawarich["paidHosting"]["allowed"], true);
    assert_eq!(dawarich["signIn"]["kind"], "FIXED_PASSWORD");
    assert_eq!(dawarich["signIn"]["variable"], Value::Null);
    let answer = hub
        .post(Some(&token), PLACEMENT, json!({ "id": "radarr" }))
        .await;
    let radarr = &answer["data"]["catalogueEntry"];
    assert_eq!(radarr["needs"], Value::Null, "{answer}");
    assert_eq!(
        radarr["paidHosting"],
        Value::Null,
        "a generated entry has none"
    );
    let answer = hub
        .post(Some(&token), PLACEMENT, json!({ "id": "qdrant" }))
        .await;
    let sign_in = &answer["data"]["catalogueEntry"]["signIn"];
    assert_eq!(sign_in["kind"], "SHOWN_ONCE", "{answer}");
    assert_eq!(
        sign_in["variable"], "QDRANT_API_KEY",
        "the value of shownOnce"
    );
}
