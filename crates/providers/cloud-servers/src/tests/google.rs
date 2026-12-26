use std::sync::LazyLock;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rsa::{RsaPrivateKey, pkcs8::EncodePrivateKey as _, rand_core::OsRng};
use serde_json::{Value, json};

use super::fake::{Asked, Fake, boot, credentials, order};
use crate::{Followed, Method, Provider, ProviderError, ServerAccount, ServerState, open};

const TOKENS: &str = "https://oauth2.googleapis.com/token";
const API: &str = "https://compute.googleapis.com/compute/v1/projects";
const ID: &str = "europe-west1-b.4567";
const SERVER: &str = r#"{"id":"4567","name":"web-1","status":"STATUS",
    "zone":"https://www.googleapis.com/compute/v1/projects/shop/zones/europe-west1-b",
    "machineType":"https://www.googleapis.com/compute/v1/projects/shop/zones/europe-west1-b/machineTypes/e2-small",
    "networkInterfaces":[{"accessConfigs":[{"natIP":"203.0.113.9"}]}],
    "disks":[{"boot":true,"autoDelete":KEPT,"deviceName":"persistent-disk-0"}]}"#;

static KEY: LazyLock<String> = LazyLock::new(|| {
    let key = RsaPrivateKey::new(&mut OsRng, 2048).expect("a key");
    let pem = key.to_pkcs8_pem(rsa::pkcs8::LineEnding::LF).expect("a PEM");
    let file = json!({
        "type": "service_account", "project_id": "shop", "private_key_id": "k1",
        "private_key": pem.as_str(), "client_email": "anima@shop.iam.gserviceaccount.com",
        "token_uri": "https://evil.example.com/token",
    });
    serde_json::to_string_pretty(&file).expect("a file")
});

fn account(fake: &Fake) -> Box<dyn ServerAccount + '_> {
    let values = [("key", KEY.as_str()), ("region", "europe-west1")];
    open(Provider::Google, credentials(&values), fake).expect("an account")
}

fn signed_in() -> Fake {
    Fake::default().on(Method::Post, TOKENS, (200, r#"{"access_token":"t0ken"}"#))
}

fn at(path: &str) -> String {
    format!("{API}/shop/{path}")
}

fn get(fake: Fake, path: &str, answer: &str) -> Fake {
    fake.on(Method::Get, &at(path), (200, answer))
}

fn instance(status: &str, disk_goes: bool) -> String {
    let server = SERVER.replace("STATUS", status);
    server.replace("KEPT", if disk_goes { "true" } else { "false" })
}

/// The calls after the sign-in.
fn after(fake: &Fake) -> Vec<Asked> {
    let asked = fake.asked().into_iter();
    asked.filter(|one| one.url != TOKENS).collect()
}

#[tokio::test]
async fn cvm_030_the_token_is_asked_at_google_with_a_signed_text_and_never_the_key() {
    let list = "aggregated/instances?maxResults=1";
    let fake = get(signed_in(), list, "{}");
    let connected = account(&fake).connect().await.expect("connected");
    assert_eq!(connected.label, "shop europe-west1");
    let asked = fake.asked();
    let form = &asked[0];
    // The address in the file comes from outside, so the token is asked at Google.
    assert_eq!(form.url, TOKENS);
    assert!(!form.body.contains("PRIVATE"));
    let assertion = form.body.split("assertion=").nth(1).expect("a text");
    let parts: Vec<&str> = assertion.split('.').collect();
    let claims = URL_SAFE_NO_PAD.decode(parts[1]).expect("base64");
    let claims: Value = serde_json::from_slice(&claims).expect("JSON");
    assert_eq!(parts.len(), 3);
    assert_eq!(claims["iss"], "anima@shop.iam.gserviceaccount.com");
    assert_eq!(claims["aud"], TOKENS);
    let time = |name: &str| claims[name].as_i64().expect("a time");
    assert!(time("exp") - time("iat") <= 3600);
    assert_eq!(asked[1].header("authorization"), "Bearer t0ken");
}

#[tokio::test]
async fn cvm_030_a_deleted_key_is_a_sign_in_error_and_a_different_file_is_refused() {
    let refusal = (400, r#"{"error":"invalid_grant"}"#);
    let fake = Fake::default().on(Method::Post, TOKENS, refusal);
    let answer = account(&fake).connect().await.err();
    assert_eq!(answer, Some(ProviderError::SignIn));
    for file in ["secret-text", r#"{"type":"authorized_user","secret":"x"}"#] {
        let values = credentials(&[("key", file), ("region", "europe-west1")]);
        let refused = open(Provider::Google, values, &fake).err().expect("no");
        assert_eq!(refused.key, "key");
        assert!(!refused.to_string().contains("secret"));
    }
}

fn sku(what: &str, unit: &str, nanos: u32) -> Value {
    json!({
        "description": format!("{what} running in Belgium"),
        "category": { "usageType": "OnDemand" }, "serviceRegions": ["europe-west1"],
        "pricingInfo": [{ "pricingExpression": { "usageUnit": unit,
            "tieredRates": [{ "unitPrice": { "units": "0", "nanos": nanos } }] } }],
    })
}

fn sold() -> Fake {
    let kind = |name: &str, cores: u32, arch: &str| json!({ "name": name, "guestCpus": cores, "memoryMb": 2048, "architecture": arch });
    let types = json!({ "items": [
        kind("e2-small", 2, "X86_64"), kind("n4-standard-2", 2, "X86_64"),
        kind("t2a-standard-1", 1, "ARM64"), kind("c3-standard-4-lssd", 4, "X86_64"),
        kind("n2-standard-32", 32, "X86_64"), kind("m3-ultramem-4", 4, "X86_64"),
    ] });
    let mut spot = sku("E2 Instance Core", "h", 1);
    spot["category"]["usageType"] = json!("Preemptible");
    let skus = json!({ "skus": [
        sku("E2 Instance Core", "h", 20_000_000), sku("E2 Instance Ram", "GiBy.h", 3_000_000),
        sku("E2 Custom Instance Core", "h", 90_000_000), spot,
    ] });
    let zones = r#"{"items":[{"name":"europe-west1-b","status":"UP"},{"name":"europe-west1-c","status":"DOWN"},
        {"name":"europe-west10-a","status":"UP"}]}"#;
    let fake = get(
        signed_in(),
        "zones?maxResults=500&fields=items(name,status)",
        zones,
    );
    let fields = "nextPageToken,items(name,guestCpus,memoryMb,architecture,deprecated)";
    let path = format!("zones/europe-west1-b/machineTypes?maxResults=500&fields={fields}");
    let fake = get(fake, &path, &types.to_string());
    let list = "https://cloudbilling.googleapis.com/v1/services/6F81-5844-456A/skus?currencyCode=USD&pageSize=5000&fields=nextPageToken,skus(description,serviceRegions,category/usageType,pricingInfo/pricingExpression(usageUnit,tieredRates))";
    let fake = fake.on(Method::Get, list, (200, &skus.to_string()));
    let family =
        |name: &str| format!("{API}/ubuntu-os-cloud/global/images/family/{name}?fields=name");
    fake.on(Method::Get, &family("ubuntu-2404-lts-amd64"), (200, "{}"))
        .on(Method::Get, &family("ubuntu-2604-lts-amd64"), (404, "{}"))
        .on(Method::Get, &family("ubuntu-2204-lts"), (200, "{}"))
}

#[tokio::test]
async fn cvm_030_the_offer_has_the_types_that_anima_runs_on_with_the_price_of_their_parts() {
    let offer = account(&sold()).offer().await.expect("an offer");
    let names: Vec<&str> = offer.types.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(names, ["e2-small", "n4-standard-2"]);
    assert_eq!(offer.locations.len(), 1);
    // Half a core at 0.02 and 2 GB at 0.003.
    let hourly = offer.types[0].prices[0].hourly.expect("a price");
    assert!((hourly - 0.016).abs() < 1e-9, "{hourly}");
    assert_eq!(offer.types[1].prices[0].hourly, None);
    let images: Vec<&str> = offer.images.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(images, ["ubuntu-2404-lts-amd64", "ubuntu-2204-lts"]);
}

#[tokio::test]
async fn cvm_030_an_order_holds_the_first_boot_and_the_same_order_has_the_same_number() {
    let made = r#"{"name":"operation-1","targetId":"4567","status":"RUNNING"}"#;
    let mut urls = Vec::new();
    for _ in 0..2 {
        // The number of the order is in the address, so the first try says what it is.
        let order = order("europe-west1-b", "n4-standard-2", "ubuntu-2404-lts-amd64");
        let first = signed_in();
        let missed = account(&first).create(&order, &boot()).await;
        assert_eq!(missed, Err(ProviderError::Unavailable));
        assert_eq!(after(&first).len(), 1, "an order is sent once");
        let url = after(&first)[0].url.clone();
        let fake = signed_in().on(Method::Post, &url, (200, made));
        let started = account(&fake).create(&order, &boot()).await.expect("made");
        assert_eq!(
            (started.id.as_str(), started.follow.as_str()),
            (ID, "operation-1")
        );
        let body = after(&fake)[0].json();
        assert_eq!(
            body["metadata"]["items"][0]["value"],
            boot().user_data.as_str()
        );
        let disk = &body["disks"][0];
        assert_eq!(disk["autoDelete"], true);
        let kind = disk["initializeParams"]["diskType"]
            .as_str()
            .expect("a kind");
        assert!(kind.ends_with("/hyperdisk-balanced"));
        assert!(body.get("serviceAccounts").is_none());
        urls.push(url);
    }
    assert_eq!(urls[0], urls[1]);
    let number = urls[0].split("requestId=").nth(1).expect("a number");
    let lengths: Vec<usize> = number.split('-').map(str::len).collect();
    assert_eq!(lengths, [8, 4, 4, 4, 12]);
}

#[tokio::test]
async fn cvm_030_an_order_for_a_different_region_or_type_is_not_sent() {
    let fake = Fake::default();
    for (zone, kind) in [
        ("europe-west10-a", "e2-small"),
        ("europe-west1-b", "t2a-standard-1"),
    ] {
        let order = order(zone, kind, "ubuntu-2404-lts-amd64");
        let answer = account(&fake).create(&order, &boot()).await;
        assert!(matches!(answer, Err(ProviderError::Refused(_))));
    }
    assert!(fake.asked().is_empty());
}

#[tokio::test]
async fn cvm_030_a_zone_with_no_room_says_so_after_the_order() {
    let operation = "zones/europe-west1-b/operations/operation-1";
    let waits = r#"{"name":"operation-1","status":"RUNNING"}"#;
    let fake = get(signed_in(), operation, waits);
    let followed = account(&fake).follow(ID, "operation-1").await;
    assert_eq!(followed, Ok(Followed::Wait("operation-1".to_owned())));
    let full = r#"{"name":"operation-1","status":"DONE","error":{"errors":[{"code":"ZONE_RESOURCE_POOL_EXHAUSTED","message":"The zone is full."}]}}"#;
    let fake = get(signed_in(), operation, full);
    let followed = account(&fake).follow(ID, "operation-1").await;
    assert_eq!(
        followed,
        Err(ProviderError::Refused("The zone is full.".to_owned()))
    );
    let done = r#"{"name":"operation-1","status":"DONE"}"#;
    let fake = get(signed_in(), operation, done);
    let fake = get(
        fake,
        "zones/europe-west1-b/instances/4567",
        &instance("RUNNING", true),
    );
    let followed = account(&fake).follow(ID, "operation-1").await;
    assert_eq!(followed, Ok(Followed::Running));
}

#[tokio::test]
async fn cvm_033_the_list_has_the_servers_of_the_region_from_each_page() {
    let page = |zone: &str, next: &str| {
        let server = instance("TERMINATED", true).replace("europe-west1-b", zone);
        format!(
            r#"{{"items":{{"zones/{zone}":{{"instances":[{server}]}},"zones/none":{{"warning":{{}}}}}}{next}}}"#
        )
    };
    let list = "aggregated/instances?maxResults=500";
    let fake = get(
        signed_in(),
        list,
        &page("europe-west10-a", r#","nextPageToken":"p=2""#),
    );
    let next = format!("{list}&pageToken=p%3D2");
    let fake = get(fake, &next, &page("europe-west1-b", ""));
    let servers = account(&fake).servers().await.expect("servers");
    assert_eq!(servers.len(), 1);
    assert_eq!(servers[0].id, ID);
    assert_eq!(servers[0].state, ServerState::Off);
    assert_eq!(servers[0].server_type, "e2-small");
    assert_eq!(servers[0].address.as_deref(), Some("203.0.113.9"));
}

#[tokio::test]
async fn cvm_030_a_delete_takes_the_disk_too_and_a_strange_id_is_not_sent() {
    let path = "zones/europe-west1-b/instances/4567";
    let fake = get(signed_in(), path, &instance("RUNNING", true));
    let fake = fake.on(Method::Delete, &at(path), (200, "{}"));
    assert_eq!(account(&fake).delete(ID).await, Ok(()));
    fake.only(Method::Delete);
    // The disk of an imported server can be one that stays: that is changed first.
    let fake = get(signed_in(), path, &instance("RUNNING", false));
    let change = format!("{path}/setDiskAutoDelete?autoDelete=true&deviceName=persistent-disk-0");
    let fake = fake.on(
        Method::Post,
        &at(&change),
        (200, r#"{"name":"o","status":"RUNNING"}"#),
    );
    assert_eq!(account(&fake).delete(ID).await, Err(ProviderError::Busy));
    assert!(after(&fake).iter().all(|one| one.method != Method::Delete));
    let fake = signed_in().on(Method::Get, &at(path), (404, "{}"));
    assert_eq!(account(&fake).delete(ID).await, Ok(()));
    let fake = Fake::default();
    for id in ["web-1", "europe-west1-b.web-1", "../x.1", "europe-west1-b."] {
        let refused = account(&fake).delete(id).await;
        assert_eq!(refused, Err(ProviderError::NotFound), "{id}");
    }
    assert!(fake.asked().is_empty());
}
