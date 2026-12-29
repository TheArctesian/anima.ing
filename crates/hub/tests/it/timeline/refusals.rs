//! What `Query.timeline` refuses (API-006).

use serde_json::json;
use sqlx::PgPool;

use super::{hour_before, signed_in, timeline};
use crate::hub::error;

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn api_006_a_bad_span_page_size_or_cursor_is_a_validation_error(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let (from, to) = hour_before();
    for bad in [
        json!({ "from": to, "to": from }),
        json!({ "to": from }),
        json!({ "first": 0 }),
        json!({ "first": 201 }),
        json!({ "after": "e1.1904212800123456.0192f5a07c3e7a529d1b3f4e5a6b7c8d" }),
    ] {
        let response = timeline(&hub, &token, bad.clone()).await;
        assert_eq!(error(&response).1, "VALIDATION", "{bad}: {response}");
    }
}
