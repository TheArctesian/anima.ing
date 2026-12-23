mod other_computers;

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    cloud::server,
    permission::key,
    yard::{Yard, text},
};
use crate::link::control::{INVITE, code, written};

const FOUND: &str = "query($a: ID!) { cloudFoundServers(account: $a) { \
    id name suggestedName state address device { name } } }";
const IMPORT: &str = "mutation($i: ImportCloudServerInput!) { importCloudServer(input: $i) { \
    server { id name state } install { line code expiresAt } } }";
const FORGET: &str = "mutation($id: ID!) { forgetCloudServer(id: $id) }";

async fn found(yard: &Yard, token: &str, account: &str) -> Vec<Value> {
    let answer = yard.hub.post(Some(token), FOUND, json!({ "a": account }));
    let answer = answer.await;
    let found = answer["data"]["cloudFoundServers"].as_array();
    found.unwrap_or_else(|| panic!("{answer}")).clone()
}

async fn import(yard: &Yard, token: &str, account: &str) -> Value {
    import_id(yard, token, (account, "7")).await
}

async fn import_id(yard: &Yard, token: &str, (account, id): (&str, &str)) -> Value {
    let input = json!({ "account": account, "server": id });
    yard.hub
        .post(Some(token), IMPORT, json!({ "i": input }))
        .await
}

/// A connected account that has the server `Web 1` with the ID 7.
async fn with_server(pool: &PgPool) -> (Yard, String) {
    let yard = Yard::new(pool).await;
    let account = yard.account().await;
    yard.cloud.state().servers.push(server(7, "Web 1"));
    yard.cloud.runs();
    (yard, account)
}

fn claim(imported: &Value) -> String {
    let code = text(&imported["data"]["importCloudServer"]["install"]["code"]);
    let rest = code.strip_prefix("anima-install.1.").unwrap();
    let (claim, invite) = rest.split_once('.').unwrap();
    assert_eq!(invite, INVITE);
    claim.to_owned()
}

/// A device at `host`, whose daemon reported the address `reported`. Each server of the fake cloud
/// has the address 192.0.2.7.
async fn device(pool: &PgPool, name: &str, host: &str, reported: Option<&str>) {
    sqlx::query(
        "with site as (insert into devices.sites (id, name, subnet) \
           values (gen_random_uuid(), 'Rack', '10.0.0.0/24') returning id), \
         made as (insert into devices.devices \
           (id, site_id, name, host, kind, os, created_at, updated_at) \
           select gen_random_uuid(), id, $1, $2, 'Server', 'linux', now(), now() from site \
           returning id), \
         ssh as (insert into devices.ssh_settings (device_id, enabled, username, auth) \
           select id, false, '', 'private_key' from made) \
         insert into devices.network_interfaces \
           (device_id, position, kind, ipv4, default_route, reported_at) \
         select id, 0, 'wired', array[$3]::inet[], true, now() from made \
         where $3 is not null",
    )
    .bind(name)
    .bind(host)
    .bind(reported)
    .execute(pool)
    .await
    .unwrap();
}

async fn devices_named(pool: &PgPool, name: &str) -> i64 {
    sqlx::query_scalar("select count(*) from devices.devices where name = $1")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_found_server_joins_with_the_line_and_the_code(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    let listed = found(&yard, &yard.token, &account).await;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["suggestedName"], "web-1", "{listed:?}");
    assert_eq!(listed[0]["state"], "RUNNING", "{listed:?}");
    assert!(listed[0]["device"].is_null(), "{listed:?}");

    let imported = import(&yard, &yard.token, &account).await;
    assert!(imported["errors"].is_null(), "{imported}");
    let claim = claim(&imported);
    let line = text(&imported["data"]["importCloudServer"]["install"]["line"]);
    assert!(line.contains("/install/0.8.42/"), "{line}");
    assert!(!line.contains(&claim), "{line}");
    assert!(!written(&pool).await.contains(&claim));
    assert_eq!(found(&yard, &yard.token, &account).await.len(), 0);
    yard.round().await;
    assert_eq!(yard.servers().await[0]["state"], "JOINING");

    yard.joins(&claim).await;
    let joined = yard.servers().await[0].clone();
    assert_eq!(joined["state"], "JOINED", "{joined}");
    assert_eq!(joined["device"]["name"], "web-1", "{joined}");
    assert_eq!(joined["providerName"], "Web 1", "{joined}");
    let again = import(&yard, &yard.token, &account).await;
    assert_eq!(code(&again), "CONFLICT", "{again}");
    assert_eq!(yard.cloud.state().orders.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_only_a_person_deletes_an_imported_server(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    let agent = key(&yard, &["CLOUD_SERVERS"]).await;
    assert_eq!(found(&yard, &agent, &account).await.len(), 1);
    let refused = import(&yard, &agent, &account).await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    import(&yard, &yard.token, &account).await;
    let id = text(&yard.servers().await[0]["id"]);
    let refused = yard.delete(&agent, &id, "web-1").await;
    assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    assert_eq!(yard.cloud.state().servers.len(), 1);
    let gone = yard.delete(&yard.token, &id, "web-1").await;
    assert!(gone["errors"].is_null(), "{gone}");
    assert_eq!(yard.cloud.state().servers.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_the_device_with_the_address_needs_no_install_and_stays_when_forgotten(
    pool: PgPool,
) {
    device(&pool, "old-web", "192.0.2.7", None).await;
    forgets_a_known_device(&pool).await;
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_device_that_reported_the_address_needs_no_install(pool: PgPool) {
    device(&pool, "old-web", "10.0.0.5", Some("192.0.2.7/24")).await;
    forgets_a_known_device(&pool).await;
}

async fn forgets_a_known_device(pool: &PgPool) {
    let (yard, account) = with_server(pool).await;
    let listed = found(&yard, &yard.token, &account).await;
    assert_eq!(listed[0]["device"]["name"], "old-web", "{listed:?}");
    let imported = import(&yard, &yard.token, &account).await;
    let imported = &imported["data"]["importCloudServer"];
    assert!(imported["install"].is_null(), "{imported}");
    assert_eq!(imported["server"]["state"], "JOINED", "{imported}");
    let variables = json!({ "id": imported["server"]["id"] });
    let forgotten = yard.hub.post(Some(&yard.token), FORGET, variables).await;
    assert!(forgotten["errors"].is_null(), "{forgotten}");
    assert_eq!(yard.servers().await.len(), 0);
    assert_eq!(yard.cloud.state().servers.len(), 1);
    assert_eq!(devices_named(pool, "old-web").await, 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_line_that_was_not_run_in_time_is_made_again(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    let first = claim(&import(&yard, &yard.token, &account).await);
    yard.later(31);
    yard.round().await;
    let failed = yard.servers().await[0].clone();
    assert_eq!(failed["state"], "FAILED", "{failed}");
    assert!(
        text(&failed["fault"]).contains("install command"),
        "{failed}"
    );
    let second = claim(&import(&yard, &yard.token, &account).await);
    assert_ne!(first, second);
    assert_eq!(yard.servers().await.len(), 1);
    yard.joins(&second).await;
    assert_eq!(yard.servers().await[0]["state"], "JOINED");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_a_refused_import_leaves_nothing(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    yard.cloud.state().newer_script = true;
    let refused = import(&yard, &yard.token, &account).await;
    assert_eq!(code(&refused), "UNAVAILABLE", "{refused}");
    yard.cloud.state().newer_script = false;
    yard.joins_link();
    let refused = import(&yard, &yard.token, &account).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
    assert_eq!(yard.servers().await.len(), 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_033_an_imported_server_does_not_count_and_a_made_one_is_not_forgotten(pool: PgPool) {
    let (yard, account) = with_server(&pool).await;
    import(&yard, &yard.token, &account).await;
    let limit = "mutation($id: ID!) { \
        setCloudAccountLimits(id: $id, input: { servers: 1, monthly: 6 }) { id } }";
    let limited = yard
        .hub
        .post(Some(&yard.token), limit, json!({ "id": account }));
    assert!(limited.await["errors"].is_null());
    let made = yard.create(&yard.token, &account, "web-2").await;
    assert!(made["errors"].is_null(), "{made}");
    let made = json!({ "id": made["data"]["createCloudServer"]["id"] });
    let refused = yard.hub.post(Some(&yard.token), FORGET, made).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");
}
