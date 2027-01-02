//! No session starts while Code is off (EXT-022).

use serde_json::json;
use sqlx::PgPool;

use super::session_starts::{START, code, ready, start};
use crate::hub::set_code;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn ext_022_no_session_starts_while_code_is_off(pool: PgPool) {
    let (daemons, _) = ready(&pool, "on").await;
    set_code(&pool, false).await;
    let launch = "00000000-0000-4000-8000-0000000000e1";

    let session = daemons.operate(START, start(launch, &json!({}))).await;
    assert_eq!(code(&session), "CONFLICT", "{session}");
    let thread = daemons.operate(super::START, super::start(launch)).await;
    assert_eq!(code(&thread), "CONFLICT", "{thread}");

    set_code(&pool, true).await;
    let session = daemons.operate(START, start(launch, &json!({}))).await;
    assert!(session["errors"].is_null(), "{session}");
}
