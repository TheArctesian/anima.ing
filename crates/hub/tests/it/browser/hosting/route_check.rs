//! H111 runs only under an approved, configured public DNS policy. The ordinary fixture keeps it off.

use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use anima_hub::{
    clock::{Clock, FixedClock},
    config,
    fleet::{access::PublicOrigin, events::Bus},
    router_at,
    schema::build_schema_with_route_check_dns,
    work::{hosting::graphql::route_check::TestDns, routes::proof::Read},
};
use chrono::{DateTime, Utc};
use serde_json::Value;
use tokio::sync::Notify;

use crate::hub::dependencies;

mod atomic;
mod two_machines;

use super::{
    Hub, PASSWORD, PUBLIC, PgPool, TARGET, TimeDelta, USERNAME, browser_hub, code, enrol, json,
    operator_cookie, post, start,
};

const ROUTE: &str = "0190a000-0000-7000-8005-000000000111";
const PREPARE: &str = "mutation($id: ID!) { prepareHostingRouteCheck(routeId: $id) {
    id revision state blocker routeId applicationId deviceId receipt { routeId }
} }";
const STATUS: &str = "query($id: ID!) { hostingRouteCheckRequest(id: $id) { id state blocker } }";
const APPROVE: &str = "mutation($input: HostingRouteCheckApprovalInput!) {
    approveHostingRouteCheck(input: $input) { id state receipt { routeId } }
}";

async fn seed(pool: &PgPool) {
    sqlx::query(
        "insert into routes.route(id, name, application_id, device_id, port, token, created_at)
         values ($1::uuid, $2, $3::uuid, $4::uuid, 3000, repeat('a', 64), $5)",
    )
    .bind(ROUTE)
    .bind("photos.apps.example.net")
    .bind("0190a000-0000-7000-8009-000000000111")
    .bind(TARGET)
    .bind(start())
    .execute(pool)
    .await
    .unwrap();
}

async fn login(hub: &Hub, code: &str) -> String {
    hub.post(
        None,
        "mutation($input: LoginInput!) { login(input: $input) { token } }",
        json!({ "input": { "username": USERNAME, "password": PASSWORD, "totpCode": code } }),
    )
    .await["data"]["login"]["token"]
        .as_str()
        .unwrap()
        .into()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h111_default_off_prepares_without_attempt_and_cannot_spend_a_code(pool: PgPool) {
    let secret = enrol(&pool).await;
    seed(&pool).await;

    let first = Hub::new(&pool, start());
    let requester = login(&first, &code(&secret, start())).await;
    let prepared = first
        .post(Some(&requester), PREPARE, json!({ "id": ROUTE }))
        .await;
    let row = &prepared["data"]["prepareHostingRouteCheck"];
    assert_eq!(row["state"], "PENDING_REVIEW", "{prepared}");
    assert_eq!(row["blocker"], "DNS_POLICY_UNAVAILABLE");
    assert_eq!(row["routeId"], ROUTE);
    assert_eq!(row["deviceId"], TARGET);
    assert!(row["receipt"].is_null());
    let duplicate = first
        .post(Some(&requester), PREPARE, json!({ "id": ROUTE }))
        .await;
    assert_eq!(&duplicate["data"]["prepareHostingRouteCheck"], row);

    let browser_time = start() + TimeDelta::seconds(30);
    let session = operator_cookie(&pool, &code(&secret, browser_time)).await;
    let now = browser_time + TimeDelta::seconds(30);
    let router = browser_hub(&pool, now);
    let proposal = json!({ "input": {
        "id": row["id"], "revision": row["revision"], "totpCode": code(&secret, now),
    } });
    let headers = [("origin", PUBLIC), ("cookie", session.as_str())];
    let disabled = post(&router, &headers, APPROVE, proposal).await.json();
    assert_eq!(
        disabled["errors"][0]["extensions"]["code"], "UNAVAILABLE",
        "{disabled}"
    );

    let (attempts, generation, used): (i64, i64, i64) = sqlx::query_as(
        "select (select count(*) from hosting.route_checks where attempt_id is not null),
                (select proof_generation from routes.route where id = $1::uuid), totp_last_step
         from access.operators",
    )
    .bind(ROUTE)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (attempts, generation, used),
        (0, 0, browser_time.timestamp() / 30)
    );

    let later = Hub::new(&pool, now);
    let sibling = login(&later, &code(&secret, now)).await;
    let hidden = later
        .post(Some(&sibling), STATUS, json!({ "id": row["id"] }))
        .await;
    let missing = later
        .post(Some(&sibling), STATUS, json!({ "id": ROUTE }))
        .await;
    assert_eq!(hidden, missing);
    assert!(missing["data"]["hostingRouteCheckRequest"].is_null());
}

#[derive(Default)]
struct Dns {
    calls: AtomicUsize,
    started: Notify,
    resume: Notify,
}

fn served(pool: &PgPool, now: DateTime<Utc>, dns: &Arc<Dns>) -> axum::Router {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
    let mut parts = dependencies(pool, clock.clone(), Bus::new(16));
    let env = BTreeMap::from([
        ("ANIMA_PUBLIC_ORIGIN".into(), PUBLIC.into()),
        (
            "ANIMA_ROUTES_CHECK_PUBLIC_NAMESPACE".into(),
            "apps.example.net".into(),
        ),
        (
            "ANIMA_ROUTES_CHECK_PUBLIC_RESOLVER".into(),
            "1.1.1.1".into(),
        ),
    ]);
    parts.config = Arc::new(config::from_env(&env).unwrap());
    let dns = Arc::clone(dns);
    let stub = TestDns(Arc::new(move |name| {
        let dns = dns.clone();
        Box::pin(async move {
            assert_eq!(name, "photos.apps.example.net");
            dns.calls.fetch_add(1, Ordering::SeqCst);
            dns.started.notify_one();
            dns.resume.notified().await;
            Read::Holds
        })
    }));
    router_at(
        build_schema_with_route_check_dns(parts, stub),
        pool.clone(),
        clock,
        PublicOrigin::new(PUBLIC.to_owned()),
    )
}

struct CheckReview {
    router: axum::Router,
    dns: Arc<Dns>,
    browser: String,
    requester: String,
    approval: Value,
    now: DateTime<Utc>,
}

impl CheckReview {
    fn headers(&self) -> [(&str, &str); 2] {
        [("origin", PUBLIC), ("cookie", self.browser.as_str())]
    }
}

async fn reviewing_route(pool: &PgPool) -> CheckReview {
    let secret = enrol(pool).await;
    seed(pool).await;
    let requester = login(&Hub::new(pool, start()), &code(&secret, start())).await;
    let auth = format!("Bearer {requester}");
    let dns = Arc::new(Dns::default());
    let preparation = served(pool, start(), &dns);
    let prepared = post(
        &preparation,
        &[("authorization", &auth)],
        PREPARE,
        json!({ "id": ROUTE }),
    )
    .await
    .json();
    let row = &prepared["data"]["prepareHostingRouteCheck"];
    assert_eq!(row["blocker"], "OPERATOR_APPROVAL_REQUIRED", "{prepared}");
    assert_eq!(dns.calls.load(Ordering::SeqCst), 0);

    let browser_time = start() + TimeDelta::seconds(30);
    let session = operator_cookie(pool, &code(&secret, browser_time)).await;
    let now = browser_time + TimeDelta::seconds(30);
    let router = served(pool, now, &dns);
    let approval = json!({ "input": {
        "id": row["id"], "revision": row["revision"], "totpCode": code(&secret, now),
    } });
    CheckReview {
        router,
        dns,
        browser: session,
        requester: auth,
        approval,
        now,
    }
}

async fn run_review(pool: &PgPool, supersede: bool) {
    let review = reviewing_route(pool).await;
    let response = approve_and_observe(pool, &review, supersede).await;
    let result = &response["data"]["approveHostingRouteCheck"];
    let expected = if supersede { "NOT_APPLIED" } else { "CHECKED" };
    assert_eq!(result["state"], expected, "{response}");
    if supersede {
        assert!(result["receipt"].is_null());
    } else {
        assert_eq!(result["receipt"]["routeId"], ROUTE);
    }
    let replay = post(
        &review.router,
        &review.headers(),
        APPROVE,
        review.approval.clone(),
    )
    .await
    .json();
    assert_eq!(replay, response);
    assert_eq!(review.dns.calls.load(Ordering::SeqCst), 1);
    assert_proof(pool, supersede).await;
}

async fn approve_and_observe(pool: &PgPool, review: &CheckReview, supersede: bool) -> Value {
    let headers = review.headers();
    let first = post(&review.router, &headers, APPROVE, review.approval.clone());
    let concurrent = async {
        review.dns.started.notified().await;
        let checking = post(&review.router, &headers, APPROVE, review.approval.clone())
            .await
            .json();
        assert_eq!(
            checking["data"]["approveHostingRouteCheck"]["state"],
            "CHECKING"
        );
        if supersede {
            sqlx::query("update routes.route set failed_reads = 2 where id = $1::uuid")
                .bind(ROUTE)
                .execute(pool)
                .await
                .unwrap();
        }
        review.dns.resume.notify_one();
    };
    let (response, ()) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        tokio::join!(first, concurrent)
    })
    .await
    .unwrap();
    response.json()
}

async fn assert_proof(pool: &PgPool, supersede: bool) {
    let (state, generation, failures, consent, application_recorded): (
        String,
        i64,
        i32,
        bool,
        bool,
    ) = sqlx::query_as(
        "select proof, proof_generation, failed_reads, machine_consent, application_recorded
         from routes.route where id = $1::uuid",
    )
    .bind(ROUTE)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(generation, 1);
    assert!(!(consent || application_recorded));
    if supersede {
        assert_eq!((state.as_str(), failures), ("waiting", 2));
    } else {
        assert_eq!((state.as_str(), failures), ("proven", 0));
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h111_same_id_replays_one_observation_and_receipt(pool: PgPool) {
    run_review(&pool, false).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h111_superseded_observation_has_no_proof_effect(pool: PgPool) {
    run_review(&pool, true).await;
}
