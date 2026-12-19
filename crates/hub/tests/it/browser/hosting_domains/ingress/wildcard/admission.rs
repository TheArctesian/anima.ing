//! What a draft of the H173 model must show before the ledger reads a hold (see `ledger.rs` for
//! the assumptions and when to delete it): an active credential, a canonical name and the H116
//! receipt of the current ingress revision.

use anima_hub::work::routes::names::{NameRefusal, NameRules, RouteName};
use sqlx::PgPool;
use uuid::Uuid;

use super::ledger::Refusal;

/// Whether the requester still holds a credential. Revocation deletes it.
pub(super) async fn active(pool: &PgPool, requester: Uuid) -> bool {
    sqlx::query_scalar("select exists (select from access.api_tokens where id = $1)")
        .bind(requester)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The canonical hostname under the real route name rules of the fixture Hub.
pub(super) fn canonical(name: &str) -> Result<String, Refusal> {
    let rules = NameRules {
        hub: "hub.control.test".into(),
        cookie_domains: vec!["auth.customer.test".into()],
    };
    match RouteName::parse(name, &rules) {
        Ok(name) => Ok(name.as_str().to_owned()),
        Err(NameRefusal::Hub | NameRefusal::CookieDomain) => Err(Refusal::Protected),
        Err(_) => Err(Refusal::Invalid),
    }
}

/// Whether the H116 receipt is the newest confirmed ingress revision of its connection. A
/// revision number and a preview digest repeat after a restore of the ingress records; the receipt
/// ID does not.
pub(super) async fn current(pool: &PgPool, connection: Uuid, ingress: Uuid) -> bool {
    sqlx::query_scalar(
        "select coalesce((select id = $2 from hosting_domains.ingress_requests
            where connection_id = $1 and confirmed_revision is not null
            order by confirmed_revision desc limit 1), false)",
    )
    .bind(connection)
    .bind(ingress)
    .fetch_one(pool)
    .await
    .unwrap()
}
