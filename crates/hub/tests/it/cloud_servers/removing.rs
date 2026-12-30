use std::sync::atomic::Ordering;

use serde_json::json;
use sqlx::PgPool;

use super::{cloud::Fault, yard::Yard};
use crate::link::control::code;

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_a_delete_needs_the_exact_name(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.ordered().await;
    for confirm in ["", "web", "WEB-1"] {
        let refused = yard.delete(&yard.token, &id, confirm).await;
        assert_eq!(code(&refused), "VALIDATION", "{refused}");
    }
    assert_eq!(yard.cloud.state().servers.len(), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_nothing_is_removed_when_the_provider_refuses(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.ordered().await;
    yard.joins_link();
    yard.cloud.state().fault = Some(Fault::RefusesDelete);
    let refused = yard.delete(&yard.token, &id, "web-1").await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");
    assert_eq!(yard.servers().await.len(), 1);
    let requests = yard.link.requests();
    let revoked = |request: &serde_json::Value| request["verb"] == "devices.revoke";
    assert!(!requests.iter().any(revoked));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cvm_030_a_server_that_is_a_different_one_now_is_not_deleted(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.ordered().await;
    yard.cloud.state().servers[0]["name"] = json!("someone-else");
    let refused = yard.delete(&yard.token, &id, "web-1").await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");
    assert_eq!(yard.cloud.state().servers.len(), 1);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn mcp_026_a_server_that_is_gone_is_in_the_audit_log_when_the_link_fails(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let id = yard.ordered().await;
    yard.joins_link();
    yard.keeps.store(true, Ordering::SeqCst);
    let deletes = async || {
        let rows = "SELECT count(*) FROM events.audit_log WHERE action = 'delete' AND target_type = 'cloud_server'";
        sqlx::query_scalar::<_, i64>(rows)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    for _ in 0..2 {
        let refused = yard.delete(&yard.token, &id, "web-1").await;
        assert!(refused["errors"].is_array(), "{refused}");
        assert_eq!(yard.cloud.state().servers.len(), 0);
        assert_eq!(yard.servers().await.len(), 1);
        assert_eq!(deletes().await, 1, "one entry for one deleted server");
    }
}
