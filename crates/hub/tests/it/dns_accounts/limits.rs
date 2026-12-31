//! What programs cannot use up for a person.

use futures_util::future::join_all;
use serde_json::json;
use sqlx::PgPool;

use super::{
    cloudflare::{Fault, ZONE},
    yard::{Yard, paperless},
};
use crate::link::control::code;

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_programs_with_too_many_proposals_do_not_stop_a_person(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let key = yard.key(&["DNS"]).await;
    for _ in 0..45 {
        let made = yard.prepare(&key, &account, paperless()).await;
        assert!(made["errors"].is_null(), "{made}");
    }
    let together = (0..8).map(|_| yard.prepare(&key, &account, paperless()));
    let made = join_all(together).await;
    let taken = made.iter().filter(|one| one["errors"].is_null()).count();
    assert_eq!(taken, 5, "{made:?}");

    let query = "mutation($i: DnsChangeInput!) { prepareDnsChange(input: $i) { id } }";
    let mut input = paperless();
    input["account"] = json!(account);
    input["domain"] = json!(ZONE);
    let variables = json!({ "i": input });
    let declared = yard.ask_as_agent(query, variables.clone()).await;
    assert_eq!(code(&declared), "CONFLICT", "{declared}");
    yard.prepared(&account, paperless()).await;

    yard.later(31);
    let after = yard.ask_as_agent(query, variables).await;
    assert!(after["errors"].is_null(), "the others expired: {after}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_programs_cannot_use_up_the_requests_of_the_token(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let key = yard.key(&["DNS"]).await;
    yard.cloudflare.state().more_domains = 60;
    let query = "query($a: ID!) { dnsDomains(account: $a) { id } }";
    let ask = json!({ "a": account });
    let before = yard.cloudflare.requests();
    for _ in 0..60 {
        let read = yard.hub.post(Some(&key), query, ask.clone()).await;
        assert!(read["errors"].is_null(), "{read}");
    }
    assert_eq!(yard.cloudflare.requests(), before + 120, "two pages each");
    let refused = yard.hub.post(Some(&key), query, ask.clone()).await;
    assert_eq!(code(&refused), "UNAVAILABLE", "{refused}");
    assert_eq!(yard.cloudflare.requests(), before + 120);
    let person = yard.ask(query, ask.clone()).await;
    assert!(person["errors"].is_null(), "{person}");
    yard.later(1);
    let later = yard.hub.post(Some(&key), query, ask).await;
    assert!(later["errors"].is_null(), "{later}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_programs_ask_for_an_open_result_within_the_same_limit(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let account = yard.account().await;
    let key = yard.key(&["DNS"]).await;
    let change = yard.prepared(&account, paperless()).await;
    yard.cloudflare.state().fault = Some(Fault::LosesAnswer);
    assert_eq!(yard.approved(&change).await["state"], "UNKNOWN");
    yard.later(3);
    let query = "query($id: ID!) { dnsChange(id: $id) { state } }";
    let before = yard.cloudflare.requests();
    for _ in 0..50 {
        let read = yard
            .hub
            .post(Some(&key), query, json!({ "id": change["id"] }))
            .await;
        assert_eq!(read["data"]["dnsChange"]["state"], "UNKNOWN", "{read}");
    }
    assert_eq!(yard.cloudflare.requests(), before + 120);
    yard.cloudflare.state().silent = false;
    assert_eq!(yard.change(&change).await["state"], "DONE", "a person");
}
