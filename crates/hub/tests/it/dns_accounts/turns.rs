//! What happens at the same time as a write or a read at the provider.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    cloudflare::{Fault, SECOND_TOKEN},
    yard::{Yard, paperless, text},
};
use crate::link::control::code;

const REPLACE: &str =
    "mutation($i: ConnectDnsAccountInput!) { connectDnsAccount(input: $i) { id } }";

fn new_token(account: &str) -> Value {
    json!({ "i": { "provider": "cloudflare", "token": SECOND_TOKEN, "replaces": account } })
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_to_disconnect_waits_for_a_write_and_nothing_is_written_after(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let change = yard.prepared(&account, paperless()).await;
    let mut other = paperless();
    other["name"] = json!("notes.example.com");
    let second = yard.prepared(&account, other).await;
    yard.later(1);
    let now = yard.totp_code();

    let held = yard.cloudflare.hold().await;
    let writes = yard.approve_by_command(&change, Some(&now));
    let meanwhile = async {
        while yard.change(&change).await["state"] != "WRITING" {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let early = yard.disconnect(&account).await;
        assert_eq!(code(&early), "CONFLICT", "after 15 seconds: {early}");
        drop(held);
    };
    let (done, ()) = tokio::join!(writes, meanwhile);
    assert_eq!(done["data"]["approveDnsChange"]["state"], "DONE", "{done}");

    let gone = yard.disconnect(&account).await;
    assert!(gone["errors"].is_null(), "{gone}");
    yard.later(1);
    let late = yard
        .approve_by_command(&second, Some(&yard.totp_code()))
        .await;
    assert_eq!(code(&late), "NOT_FOUND", "{late}");
    assert_eq!(yard.cloudflare.state().writes.len(), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_new_token_does_not_bring_a_disconnected_account_back(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let before = yard.cloudflare.requests();
    let held = yard.cloudflare.hold().await;
    let replaces = yard.ask(REPLACE, new_token(&account));
    let meanwhile = async {
        yard.cloudflare.asked_after(before).await;
        let gone = yard.disconnect(&account).await;
        assert!(gone["errors"].is_null(), "{gone}");
        drop(held);
    };
    let (replaced, ()) = tokio::join!(replaces, meanwhile);
    assert_eq!(code(&replaced), "NOT_FOUND", "{replaced}");
    let secrets: i64 = sqlx::query_scalar("select count(*) from credentials.source_secrets")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(secrets, 0);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_a_read_that_began_too_early_does_not_say_that_a_write_was_lost(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let change = yard.prepared(&account, paperless()).await;
    yard.cloudflare.state().fault = Some(Fault::LosesWrite);
    assert_eq!(yard.approved(&change).await["state"], "UNKNOWN");
    yard.cloudflare.state().fault = None;
    yard.cloudflare.state().silent = false;

    let before = yard.cloudflare.requests();
    let held = yard.cloudflare.hold().await;
    let slow = yard.records(&account);
    let meanwhile = async {
        yard.cloudflare.asked_after(before).await;
        yard.later(3);
        drop(held);
    };
    tokio::join!(slow, meanwhile);
    let state: String =
        sqlx::query_scalar("select state from hosting_domains.dns_changes where id = $1::uuid")
            .bind(text(&change["id"]))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(state, "unknown");
    assert_eq!(yard.change(&change).await["state"], "FAILED");
}
