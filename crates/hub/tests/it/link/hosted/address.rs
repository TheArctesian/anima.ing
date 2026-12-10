//! `hostedLinkAddress` through the hub and a fake link (HMD-082, HM-D42; hosted-access.md,
//! Section 4): only the cloud's key gets the address, and the address holds the pre-shared key of
//! the link, so it reaches no entry, event, error or log line (LNK-008, LOG-007).

use anima_hub::{fleet::events::process_log, schema::Dependencies};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{CLOUD_KEY, hosted_parts};
use crate::{
    hub::{Hub, start},
    link::control::{FakeLink, code, ok, written},
    logs::Capture,
};

const ADDRESS: &str = "address-of-the-test-hub-with-its-key-0123456789";
const CALL: &str = "mutation($k: String!) { hostedLinkAddress(cloudKey: $k) }";

fn hosted(pool: &PgPool, link: &FakeLink, folder: &tempfile::TempDir) -> Hub {
    let parts: Dependencies = hosted_parts(pool, link, folder);
    Hub::serving(pool, parts)
}

async fn ask(hub: &Hub, key: &str) -> Value {
    hub.post(None, CALL, json!({ "k": key })).await
}

fn logging() -> (Capture, tracing::subscriber::DefaultGuard) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("debug", move || writer.clone()).unwrap();
    let guard = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    (capture, guard)
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_082_the_cloud_key_gets_the_address_of_the_hub_and_nothing_records_it(pool: PgPool) {
    let (capture, _guard) = logging();
    let link = FakeLink::start(|_| ok(&json!(ADDRESS)));
    let folder = tempfile::tempdir().unwrap();
    let hub = hosted(&pool, &link, &folder);

    let (headers, response) = hub
        .post_with_headers(None, CALL, json!({ "k": CLOUD_KEY }))
        .await;

    assert!(response["errors"].is_null(), "{response}");
    assert_eq!(response["data"]["hostedLinkAddress"], ADDRESS);
    assert_eq!(headers["cache-control"], "no-store");
    assert_eq!(link.requests(), [json!({ "verb": "address.show" })]);
    let stored = written(&pool).await;
    assert!(!stored.contains(ADDRESS), "{stored}");
    let log = capture.text();
    assert!(!log.contains(ADDRESS) && !log.contains(CLOUD_KEY), "{log}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_082_no_address_without_the_cloud_key_of_a_hosted_hub(pool: PgPool) {
    let link = FakeLink::start(|_| ok(&json!(ADDRESS)));
    let folder = tempfile::tempdir().unwrap();

    let wrong = ask(&hosted(&pool, &link, &folder), "not the cloud key").await;
    assert_eq!(code(&wrong), "UNAUTHENTICATED", "{wrong}");
    let own = ask(&Hub::new(&pool, start()), CLOUD_KEY).await;
    assert_eq!(code(&own), "FORBIDDEN", "{own}");

    assert!(link.requests().is_empty(), "the link was asked");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_082_a_reply_that_the_hub_cannot_read_is_never_repeated(pool: PgPool) {
    let (capture, _guard) = logging();
    let link = FakeLink::start(|_| format!("{ADDRESS}\n"));
    let folder = tempfile::tempdir().unwrap();

    let response = ask(&hosted(&pool, &link, &folder), CLOUD_KEY).await;

    assert_eq!(code(&response), "UNAVAILABLE", "{response}");
    assert!(!response.to_string().contains(ADDRESS), "{response}");
    let log = capture.text();
    assert!(log.contains("link control call failed"), "{log}");
    assert!(!log.contains(ADDRESS), "{log}");
}
