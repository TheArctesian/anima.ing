//! The machine check of a Catalogue override binds one exact reviewed request (H177 review).
//!
//! These tests run production Hub code: the signed K10 report route and its H75 admission
//! acceptance, and the signed K10 claim route. The request, check and probe rows are synthetic
//! rows of the disposable Hub (`fixture.rs`), because no shipped recipe has reviewed override
//! slots, so no GraphQL root of the Hub can prepare or check a request on this tree.

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Work, fixture::RequestRow};
use crate::daemon::harness::DOCKER_HOST;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h177_a_passing_machine_check_binds_only_the_reviewed_request(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(DOCKER_HOST).await;
    let life = TimeDelta::seconds(60);

    let exact = RequestRow::new(&work).await;
    let (probe, asked) = exact
        .probe_in(&work, ("finishing", json!({})), (1, life))
        .await;
    let answer = work.report(&daemon, &passed(probe, &asked)).await;
    assert_eq!(answer.0, StatusCode::OK, "{answer:?}");
    assert!(admitted(&work, probe).await.is_some());

    let other = RequestRow::new(&work).await;
    let substitutions = [
        json!({"planDigest": "b".repeat(64)}),
        json!({"application": Uuid::now_v7()}),
        json!({"requestId": other.id}),
        json!({"requestRevision": 2}),
    ];
    for substitute in substitutions {
        let request = RequestRow::new(&work).await;
        let (probe, asked) = request
            .probe_in(&work, ("finishing", substitute), (1, life))
            .await;
        refused(&work, &daemon, probe, &passed(probe, &asked)).await;
    }

    let request = RequestRow::new(&work).await;
    let (probe, asked) = request
        .probe_in(&work, ("finishing", json!({})), (1, life))
        .await;
    let mut other_plan = passed(probe, &asked);
    other_plan["result"]["admission"]["planDigest"] = json!("c".repeat(64));
    refused(&work, &daemon, probe, &other_plan).await;

    let request = RequestRow::new(&work).await;
    let (probe, asked) = request
        .probe_in(&work, ("finishing", json!({})), (1, life))
        .await;
    approve(&work, request.id).await;
    refused(&work, &daemon, probe, &passed(probe, &asked)).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h177_a_passing_machine_check_ends_at_its_earliest_deadline(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(DOCKER_HOST).await;
    let claimed = work.now();

    let request = RequestRow::new(&work).await;
    let (probe, asked) = request
        .probe_in(&work, ("finishing", json!({})), (1, TimeDelta::seconds(60)))
        .await;
    work.report(&daemon, &passed(probe, &asked)).await;
    assert_eq!(
        admitted(&work, probe).await,
        Some(claimed + TimeDelta::seconds(45))
    );

    let browser = RequestRow::new(&work).await;
    let (probe, asked) = browser
        .probe_in(&work, ("finishing", json!({})), (1, TimeDelta::seconds(15)))
        .await;
    work.report(&daemon, &passed(probe, &asked)).await;
    assert_eq!(
        admitted(&work, probe).await,
        Some(claimed + TimeDelta::seconds(15))
    );

    let requester = RequestRow::new(&work).await;
    requester_expires(&work, requester.id, claimed + TimeDelta::seconds(10)).await;
    let (probe, asked) = requester
        .probe_in(&work, ("finishing", json!({})), (1, TimeDelta::seconds(60)))
        .await;
    work.report(&daemon, &passed(probe, &asked)).await;
    assert_eq!(
        admitted(&work, probe).await,
        Some(claimed + TimeDelta::seconds(10))
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h177_a_machine_check_reported_after_a_deadline_gets_no_admission(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(DOCKER_HOST).await;
    let life = (1, TimeDelta::seconds(60));

    let expired = RequestRow::new(&work).await;
    request_expired(&work, expired.id).await;
    let (probe, asked) = expired
        .probe_in(&work, ("finishing", json!({})), life)
        .await;
    refused(&work, &daemon, probe, &passed(probe, &asked)).await;

    let requester = RequestRow::new(&work).await;
    requester_expires(&work, requester.id, work.now() - TimeDelta::seconds(1)).await;
    let (probe, asked) = requester
        .probe_in(&work, ("finishing", json!({})), life)
        .await;
    refused(&work, &daemon, probe, &passed(probe, &asked)).await;

    let idle = RequestRow::new(&work).await;
    requester_expires(&work, idle.id, work.now() + TimeDelta::hours(1)).await;
    requester_idles(&work, idle.id, work.now() - TimeDelta::seconds(61)).await;
    let (probe, asked) = idle.probe_in(&work, ("finishing", json!({})), life).await;
    refused(&work, &daemon, probe, &passed(probe, &asked)).await;
    // The last case needs a current requester credential.
    requester_idles(&work, idle.id, work.now()).await;

    let browser = RequestRow::new(&work).await;
    let (probe, asked) = browser
        .probe_in(&work, ("finishing", json!({})), (1, TimeDelta::seconds(2)))
        .await;
    work.daemons.clock.advance(TimeDelta::seconds(3));
    refused(&work, &daemon, probe, &passed(probe, &asked)).await;
}

/// Negative control: it pins a gap and proves no guard. No shipped recipe has reviewed override
/// slots, so the claim recheck refuses each probe, also one whose request, check, requester and
/// device revision are exact and whose recipe revision is a real shipped revision.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h177_negative_control_no_probe_is_claimed_without_an_eligible_shipped_recipe(
    pool: sqlx::PgPool,
) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(DOCKER_HOST).await;
    let entry = work
        .daemons
        .operate(
            "{ catalogueEntry(id:\"vaultwarden\") { hostingRevision } }",
            json!({}),
        )
        .await;
    let revision = entry["data"]["catalogueEntry"]["hostingRevision"].clone();
    assert!(revision.is_string(), "{entry}");
    let request = RequestRow::new(&work).await;
    sqlx::query(
        "UPDATE hosting.catalogue_override_requests
         SET intent = jsonb_set(intent, '{recipeRevision}', $2) WHERE id = $1",
    )
    .bind(request.id)
    .bind(&revision)
    .execute(&work.pool)
    .await
    .unwrap();
    let (probe, _) = request
        .probe_in(&work, ("queued", json!({})), (1, TimeDelta::seconds(15)))
        .await;

    let (status, body) = work.claim(&daemon, &capable()).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let state: String = sqlx::query_scalar("SELECT state FROM jobs.jobs WHERE id = $1")
        .bind(probe)
        .fetch_one(&work.pool)
        .await
        .unwrap();
    assert_eq!(state, "queued");
}

fn capable() -> Value {
    json!({
        "device": DOCKER_HOST, "switch": "off", "applications": "on",
        "types": ["application_admission", "catalogue_override_apply"], "kinds": ["host"],
        "os": "linux", "architecture": "x86_64",
        "free": {"slots": 0, "memoryBytes": 0, "diskBytes": 0}, "holds": [], "unclean": false
    })
}

/// The passing final report of the machine for the parameters that it was given.
fn passed(probe: Uuid, asked: &Value) -> Value {
    json!({
        "id": probe, "attempt": 1, "state": "done",
        "result": {
            "outcome": "succeeded", "seconds": 1,
            "cleanup": {"isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none"},
            "admission": {
                "version": 1, "requestId": asked["requestId"],
                "requestRevision": asked["requestRevision"], "planDigest": asked["planDigest"],
                "application": asked["application"], "admissionId": Uuid::new_v4(),
            }
        }
    })
}

async fn refused(work: &Work, daemon: &str, probe: Uuid, report: &Value) {
    let answer = work.report(daemon, report).await;
    assert_eq!(answer.0, StatusCode::BAD_REQUEST, "{answer:?}");
    assert_eq!(admitted(work, probe).await, None);
}

/// The end of the admission that the Hub recorded for the check of `probe`, if any.
async fn admitted(work: &Work, probe: Uuid) -> Option<DateTime<Utc>> {
    sqlx::query_scalar(
        "SELECT valid_until FROM hosting.catalogue_override_checks
         WHERE job_id = $1 AND admission_id IS NOT NULL",
    )
    .bind(probe)
    .fetch_optional(&work.pool)
    .await
    .unwrap()
}

/// What the approval writes: the request queued its one apply.
async fn approve(work: &Work, request: Uuid) {
    sqlx::query(
        "UPDATE hosting.catalogue_override_requests
         SET queued_job_id = gen_random_uuid(), approved_at = created_at + interval '1 second',
             approved_by = requester_id, approved_until = expires_at
         WHERE id = $1",
    )
    .bind(request)
    .execute(&work.pool)
    .await
    .unwrap();
}

async fn requester_expires(work: &Work, request: Uuid, at: DateTime<Utc>) {
    sqlx::query(
        "UPDATE access.api_tokens SET expires_at = $2
         WHERE id = (SELECT requester_id FROM hosting.catalogue_override_requests WHERE id = $1)",
    )
    .bind(request)
    .bind(at)
    .execute(&work.pool)
    .await
    .unwrap();
}

async fn request_expired(work: &Work, request: Uuid) {
    sqlx::query(
        "UPDATE hosting.catalogue_override_requests
         SET created_at = $2 - interval '3 minutes', expires_at = $2 - interval '1 second'
         WHERE id = $1",
    )
    .bind(request)
    .bind(work.now())
    .execute(&work.pool)
    .await
    .unwrap();
}

/// The requester credential of `request` goes idle 60 seconds after `used`.
async fn requester_idles(work: &Work, request: Uuid, used: DateTime<Utc>) {
    sqlx::query(
        "UPDATE access.api_tokens SET idle_seconds = 60, last_used_at = $2
         WHERE id = (SELECT requester_id FROM hosting.catalogue_override_requests WHERE id = $1)",
    )
    .bind(request)
    .bind(used)
    .execute(&work.pool)
    .await
    .unwrap();
}
