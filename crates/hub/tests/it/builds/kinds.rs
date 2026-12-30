//! A builder token is its own kind and scope and stands for no operator (R-107, D-1, BLD-022).

use anima_hub::fleet::access;
use sqlx::PgPool;

use super::harness::{enrol, operator};
use crate::hub::{Hub, start};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn bld_022_a_builder_token_opens_no_tunnel(pool: PgPool) {
    let operator = operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let builder = enrol(&hub, &operator, "pop-os").await;
    let tunnel = access::operator_for_token(&pool, &builder.token, start()).await;
    assert!(matches!(tunnel, Err(access::Error::Unauthenticated)));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn bld_022_the_database_keeps_the_builder_scope_on_the_builder_kind_alone(pool: PgPool) {
    let operator = operator(&pool).await;
    let hub = Hub::new(&pool, start());
    enrol(&hub, &operator, "pop-os").await;
    let token: uuid::Uuid = sqlx::query_scalar("SELECT token_id FROM builds.builders")
        .fetch_one(&pool)
        .await
        .unwrap();
    for (kind, scope) in [
        ("builder", "write"),
        ("builder", "read"),
        ("login", "builder"),
    ] {
        let changed =
            sqlx::query("UPDATE access.api_tokens SET kind = $2, scope = $3 WHERE id = $1")
                .bind(token)
                .bind(kind)
                .bind(scope)
                .execute(&pool)
                .await;
        assert!(changed.is_err(), "{kind} {scope}");
    }
}
