//! Computer installation (HM-T33, R-240 c): only the computer that joined with the invite trades
//! its claim, once. No invite, claim or code reaches an entry or a log line (LOG-007).

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use anima_hub::fleet::events::process_log;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    control::{FakeLink, INVITE, KEY, code, hub_over, ok, refusal, written},
    hosted::{CLOUD_KEY, hosted_parts},
};
use crate::{
    hub::{Hub, start},
    logs::Capture,
};

const COMPUTER: &str = "[fd41:4e49:4d41::7]";
const CREATE: &str = "mutation($n: String!) { \
    createComputerInstall(name: $n) { invite claim expiresAt } }";
const CLAIM: &str = "mutation($c: String!, $os: OperatingSystem!) { \
    claimComputerEnrolment(claim: $c, os: $os) { code expiresAt } }";
const DEVICES: &str =
    "{ devices(first: 50) { edges { node { name host kind os site { name subnet } } } } }";

/// Lists `build-1` once an invite is made, and holds an older `build-1` invite until it is cancelled.
fn computer_link(others: &'static [(&'static str, &'static str)]) -> FakeLink {
    let joined = Arc::new(AtomicBool::new(false));
    let cancelled = Arc::new(AtomicBool::new(false));
    FakeLink::start(move |request| match request["verb"].as_str() {
        Some("invites.make") => {
            joined.store(true, Ordering::SeqCst);
            ok(&json!({ "invite": INVITE, "expires": "2030-05-06T12:00:00Z" }))
        }
        Some("invites.list") if cancelled.load(Ordering::SeqCst) => ok(&json!([])),
        Some("invites.list") => ok(&json!([
            { "id": "old1", "name": "build-1", "expires": "2030-05-06T11:00:00Z" },
            { "id": "else", "name": "laptop", "expires": "2030-05-06T11:00:00Z" },
        ])),
        Some("invites.cancel") => {
            cancelled.store(true, Ordering::SeqCst);
            ok(&Value::Null)
        }
        _ => {
            let joined = joined.load(Ordering::SeqCst).then_some(("build-1", "::7"));
            let listed: Vec<Value> = (others.iter().copied().chain(joined))
                .map(|(name, host)| link_device(name, host))
                .collect();
            ok(&Value::Array(listed))
        }
    })
}

fn link_device(name: &str, host: &str) -> Value {
    json!({
        "key": KEY, "fingerprint": "1a2b3c4d", "name": name,
        "address": format!("fd41:4e49:4d41{host}"), "expires": "2030-08-03T12:00:00Z",
        "streams": 1, "path": "direct",
    })
}

async fn install(hub: &Hub, token: &str) -> Value {
    let made = hub
        .post(Some(token), CREATE, json!({ "n": "build-1" }))
        .await;
    assert!(made["errors"].is_null(), "{made}");
    made["data"]["createComputerInstall"].clone()
}

async fn claim(computer: &Hub, claim: &Value) -> Value {
    computer
        .post(None, CLAIM, json!({ "c": claim, "os": "LINUX" }))
        .await
}

async fn devices(hub: &Hub, token: &str) -> Vec<Value> {
    let listed = hub.post(Some(token), DEVICES, json!({})).await;
    let edges = listed["data"]["devices"]["edges"]
        .as_array()
        .unwrap_or_else(|| panic!("{listed}"));
    edges.iter().map(|edge| edge["node"].clone()).collect()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t33_the_computer_that_joined_trades_the_claim_for_a_code_of_its_new_device(
    pool: PgPool,
) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("debug", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    let link = computer_link(&[]);
    let (hub, token) = hub_over(&pool, &link).await;
    let computer = hub.from(COMPUTER);

    let made = install(&hub, &token).await;
    assert_eq!(made["invite"], INVITE);
    let secret = made["claim"].as_str().unwrap().to_owned();
    assert_eq!(secret.len(), 43, "256 bits in base64url");

    let enrolled = claim(&computer, &made["claim"]).await;
    assert!(enrolled["errors"].is_null(), "{enrolled}");
    let enrolment = enrolled["data"]["claimComputerEnrolment"]["code"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(enrolment.starts_with("anima_enrol_"), "{enrolment}");
    assert_eq!(
        devices(&hub, &token).await,
        [json!({
            "name": "build-1", "host": "fd41:4e49:4d41::7", "kind": "server", "os": "LINUX",
            "site": { "name": "Link", "subnet": "fd41:4e49:4d41::/48" },
        })]
    );

    let again = claim(&computer, &made["claim"]).await;
    assert_eq!(
        code(&again),
        "UNAUTHENTICATED",
        "a claim works once: {again}"
    );
    let stored = written(&pool).await;
    assert!(
        stored.contains("Made a daemon enrolment code for build-1."),
        "{stored}"
    );
    for text in [stored, capture.text()] {
        for secret in [INVITE, secret.as_str(), enrolment.as_str()] {
            assert!(!text.contains(secret), "{text}");
        }
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t33_a_claim_from_another_computer_of_the_link_is_refused_and_spent(pool: PgPool) {
    let link = computer_link(&[("other", "::9")]);
    let (hub, token) = hub_over(&pool, &link).await;
    let made = install(&hub, &token).await;

    let other = hub.from("[fd41:4e49:4d41::9]");
    let refused = claim(&other, &made["claim"]).await;
    assert_eq!(code(&refused), "UNAUTHENTICATED", "{refused}");
    let computer = hub.from(COMPUTER);
    let spent = claim(&computer, &made["claim"]).await;
    assert_eq!(
        code(&spent),
        "UNAUTHENTICATED",
        "the claim is spent: {spent}"
    );
    assert_eq!(devices(&hub, &token).await, Vec::<Value>::new());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t33_a_claim_from_off_the_link_spends_nothing(pool: PgPool) {
    let link = computer_link(&[("other", "::9")]);
    let (hub, token) = hub_over(&pool, &link).await;
    let made = install(&hub, &token).await;

    let refused = claim(&hub, &made["claim"]).await;
    assert_eq!(code(&refused), "UNAUTHENTICATED", "{refused}");
    let enrolled = claim(&hub.from(COMPUTER), &made["claim"]).await;
    assert!(enrolled["errors"].is_null(), "{enrolled}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t33_a_new_install_cancels_the_open_invites_of_its_name(pool: PgPool) {
    let link = computer_link(&[]);
    let (hub, token) = hub_over(&pool, &link).await;
    install(&hub, &token).await;
    let cancelled: Vec<Value> = (link.changes().into_iter())
        .filter(|change| change["verb"] == "invites.cancel")
        .collect();
    assert_eq!(
        cancelled,
        [json!({ "verb": "invites.cancel", "args": { "id": "old1" } })]
    );
    let stored = written(&pool).await;
    assert!(stored.contains("invitesCancelled"), "{stored}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t33_a_name_that_two_devices_of_the_link_have_gets_no_install_code(pool: PgPool) {
    let link = computer_link(&[("build-1", "::8"), ("build-1", "::9")]);
    let (hub, token) = hub_over(&pool, &link).await;
    let made = hub
        .post(Some(&token), CREATE, json!({ "n": "build-1" }))
        .await;
    assert_eq!(code(&made), "CONFLICT", "{made}");
    assert!(made["data"].is_null(), "{made}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t33_a_second_install_of_a_computer_on_the_link_gets_a_claim_and_keeps_its_device(
    pool: PgPool,
) {
    let link = computer_link(&[]);
    let (hub, token) = hub_over(&pool, &link).await;
    let computer = hub.from(COMPUTER);
    let first = install(&hub, &token).await;
    let enrolled = claim(&computer, &first["claim"]).await;
    assert!(enrolled["errors"].is_null(), "{enrolled}");

    let second = install(&hub, &token).await;
    assert!(second["invite"].is_null(), "{second}");
    let enrolled = claim(&computer, &second["claim"]).await;
    assert!(enrolled["errors"].is_null(), "{enrolled}");
    assert_eq!(devices(&hub, &token).await.len(), 1);
    let invites: Vec<Value> = (link.changes().into_iter())
        .filter(|change| change["verb"] == "invites.make")
        .collect();
    let args = json!({ "name": "build-1", "minutes": 10 });
    assert_eq!(invites, [json!({ "verb": "invites.make", "args": args })]);
    // A claim with no invite lives as long.
    let ends = second["expiresAt"]
        .as_str()
        .unwrap()
        .parse::<DateTime<Utc>>();
    assert_eq!(ends.unwrap(), start() + TimeDelta::minutes(10));
}

/// The hub can be newer than the link that a person starts beside it.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t70_a_link_that_knows_no_shorter_life_still_gives_an_invite_for_the_install(
    pool: PgPool,
) {
    let link = FakeLink::start(|request| match request["verb"].as_str() {
        Some("invites.make") if request["args"].get("minutes").is_some() => refusal("bad_request"),
        Some("invites.make") => {
            ok(&json!({ "invite": INVITE, "expires": start() + TimeDelta::minutes(15) }))
        }
        _ => ok(&json!([])),
    });
    let (hub, token) = hub_over(&pool, &link).await;
    let made = install(&hub, &token).await;
    assert_eq!(made["invite"], INVITE);
    let ends = made["expiresAt"].as_str().unwrap();
    assert_eq!(
        ends.parse::<DateTime<Utc>>().unwrap(),
        start() + TimeDelta::minutes(10)
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t33_the_install_needs_a_signed_in_operator(pool: PgPool) {
    let link = computer_link(&[]);
    let (hub, _) = hub_over(&pool, &link).await;
    let response = hub.post(None, CREATE, json!({ "n": "build-1" })).await;
    assert_eq!(code(&response), "UNAUTHENTICATED", "{response}");
    assert_eq!(link.changes(), Vec::<Value>::new());
}

const HOSTED: &str = "mutation($k: String!, $n: String!) { \
    hostedComputerInstall(cloudKey: $k, name: $n) { invite claim expiresAt } }";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t70_a_computer_approved_at_the_cloud_becomes_a_device_and_gets_no_token(pool: PgPool) {
    let (link, folder) = (computer_link(&[]), tempfile::tempdir().unwrap());
    let cloud = Hub::serving(&pool, hosted_parts(&pool, &link, &folder));
    let computer = cloud.from(COMPUTER);
    let made = cloud
        .post(None, HOSTED, json!({ "k": CLOUD_KEY, "n": "build-1" }))
        .await;
    assert!(made["errors"].is_null(), "{made}");
    let made = &made["data"]["hostedComputerInstall"];
    assert_eq!(made["invite"], INVITE);
    let secret = made["claim"].as_str().unwrap();

    // The claim is of the computer book: neither call that gives a token of the operator takes it.
    for call in ["claimDeviceToken", "claimCommandLineToken"] {
        let query = format!("mutation($c: String!) {{ {call}(claim: $c) {{ token }} }}");
        let refused = computer.post(None, &query, json!({ "c": secret })).await;
        assert_eq!(code(&refused), "UNAUTHENTICATED", "{call}: {refused}");
    }
    let enrolled = claim(&computer, &made["claim"]).await;
    let enrolment = enrolled["data"]["claimComputerEnrolment"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("{enrolled}"));
    assert!(enrolment.starts_with("anima_enrol_"), "{enrolment}");
    let stored = written(&pool).await;
    for hidden in [INVITE, secret, enrolment, CLOUD_KEY] {
        assert!(!stored.contains(hidden), "{stored}");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hm_t70_only_the_cloud_key_of_a_hosted_hub_admits_a_computer(pool: PgPool) {
    let (link, folder) = (computer_link(&[]), tempfile::tempdir().unwrap());
    let cloud = Hub::serving(&pool, hosted_parts(&pool, &link, &folder));
    for key in ["", "wrong"] {
        let refused = cloud
            .post(None, HOSTED, json!({ "k": key, "n": "build-1" }))
            .await;
        assert_eq!(code(&refused), "UNAUTHENTICATED", "{refused}");
    }
    let (own, _) = hub_over(&pool, &link).await;
    let refused = own
        .post(None, HOSTED, json!({ "k": CLOUD_KEY, "n": "build-1" }))
        .await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    assert_eq!(link.changes(), Vec::<Value>::new());
}
