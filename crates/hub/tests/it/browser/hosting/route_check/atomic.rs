use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use super::{
    APPROVE, Dns, Hub, PREPARE, PUBLIC, PgPool, ROUTE, STATUS, TimeDelta, code, enrol, login,
    operator_cookie, post, seed, served, start,
};
use serde_json::json;

async fn no_partial_commit(pool: &PgPool, constraint: &str) {
    let secret = enrol(pool).await;
    seed(pool).await;

    let requester = login(&Hub::new(pool, start()), &code(&secret, start())).await;
    let auth = format!("Bearer {requester}");
    let dns = Arc::new(Dns::default());
    let prep = served(pool, start(), &dns);
    let draft = post(
        &prep,
        &[("authorization", &auth)],
        PREPARE,
        json!({ "id": ROUTE }),
    )
    .await
    .json();
    let row = &draft["data"]["prepareHostingRouteCheck"];
    assert_eq!(row["blocker"], "OPERATOR_APPROVAL_REQUIRED", "{draft}");

    let browser_time = start() + TimeDelta::seconds(30);
    let session = operator_cookie(pool, &code(&secret, browser_time)).await;
    let now = browser_time + TimeDelta::seconds(30);
    let router = served(pool, now, &dns);
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let proposal = json!({ "input": {
        "id": row["id"], "revision": row["revision"], "totpCode": code(&secret, now),
    } });
    let apply = post(&router, &headers, APPROVE, proposal.clone());
    let inject_commit_failure = async {
        dns.started.notified().await;
        sqlx::query(constraint).execute(pool).await.unwrap();
        dns.resume.notify_one();
    };
    let (response, ()) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(apply, inject_commit_failure)
    })
    .await
    .unwrap();
    let failed = response.json();
    assert_eq!(
        failed["errors"][0]["extensions"]["code"], "INTERNAL",
        "{failed}"
    );

    let later = served(pool, now + TimeDelta::seconds(11), &dns);
    let replay = post(&later, &headers, APPROVE, proposal).await.json();
    let outcome = &replay["data"]["approveHostingRouteCheck"];
    assert_eq!(outcome["state"], "INDETERMINATE", "{replay}");
    assert!(outcome["receipt"].is_null());
    let status = post(
        &later,
        &[("authorization", &auth)],
        STATUS,
        json!({ "id": row["id"] }),
    )
    .await
    .json();
    assert_eq!(
        status["data"]["hostingRouteCheckRequest"]["state"], "INDETERMINATE",
        "{status}"
    );
    assert_eq!(dns.calls.load(Ordering::SeqCst), 1);

    let rolled_back: (String, i64, i32, bool, bool, i64) = sqlx::query_as(
        "select route.proof, route.proof_generation, route.failed_reads,
                route.checked_at is null, request_row.receipt is null,
                (select count(*) from events.audit_log where change ? 'routeCheckId')
         from routes.route route join hosting.route_checks request_row on request_row.route_id = route.id
         where route.id = $1::uuid",
    )
    .bind(ROUTE)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(rolled_back, ("waiting".into(), 0, 0, true, true, 0));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h111_receipt_failure_does_not_commit_proof(pool: PgPool) {
    no_partial_commit(
        &pool,
        "alter table hosting.route_checks add constraint no_fixture_receipt check (receipt is null)",
    )
    .await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h111_audit_failure_does_not_commit_proof_or_receipt(pool: PgPool) {
    no_partial_commit(
        &pool,
        "alter table events.audit_log add constraint no_fixture_audit
         check (not (change ? 'routeCheckId'))",
    )
    .await;
}
