//! Who approves a DNS change without a code (HOST-076): only a person in a browser, because a
//! program can use the sign-in of the command.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{PUBLIC, browser_hub, browser_token, cookie, post};
use crate::hub::{Hub, set_operator, start};

const APPROVE: &str = "mutation($i: ApproveDnsChangeInput!) { approveDnsChange(input: $i) { id } }";

fn code(response: &Value) -> &Value {
    &response["errors"][0]["extensions"]["code"]
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn host_076_only_a_browser_session_approves_without_a_second_factor(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let no_change =
        json!({ "i": { "id": "0190a000-0000-7000-8022-000000000001", "digest": "none" } });
    let refused = hub.post(Some(&login), APPROVE, no_change.clone()).await;
    assert_eq!(code(&refused), "CONFLICT", "{refused}");

    let browser = browser_hub(&pool, start());
    let cookie = cookie(&browser_token(&browser).await);
    let headers = [("cookie", &*cookie), ("origin", PUBLIC)];
    let looked = post(&browser, &headers, APPROVE, no_change).await.json();
    assert_eq!(
        code(&looked),
        "NOT_FOUND",
        "past the second factor: {looked}"
    );
}
