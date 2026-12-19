//! H180: a page with a cursor after the grant expiry reads the uniform null of R-864, not a
//! refusal of the cursor. Production Hub code, not a model. Record:
//! `docs/research/hosting/h180-observability-gaps.md`.

use super::{
    Actor, PVE_01, PgPool, TimeDelta, Value, Work, bearer, enqueue, finish, json, key, summary,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h180_a_cursor_after_the_grant_expiry_reads_null_and_not_a_refusal(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    finish(&work, &daemon, ("application_apply", "done")).await;
    // The grant of `key` expires one day after its issue.
    let issued = key(&work, "expiring-scope", true).await;
    let token = bearer(&issued);
    enqueue(&work, PVE_01, (false, Actor::for_tests()))
        .await
        .unwrap();
    finish(&work, &daemon, ("application_apply", "failed")).await;
    let first = summary(&work, token, (PVE_01, Value::Null)).await;
    let page = &first["data"]["chosen"]["pageInfo"];
    assert_eq!(page["hasNextPage"], true, "{first}");
    let cursor = page["endCursor"].clone();
    assert!(cursor.is_string(), "{first}");

    work.daemons.clock.advance(TimeDelta::days(1));
    let second = summary(&work, token, (PVE_01, cursor)).await;
    assert_eq!(second, json!({ "data": { "chosen": null } }));
    let fresh = summary(&work, token, (PVE_01, Value::Null)).await;
    assert_eq!(fresh, second);
}
