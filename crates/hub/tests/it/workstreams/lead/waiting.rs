//! What happens while a call of a lead waits for a lock, and what a call holds (WKS-013, WKS-014).

use std::{cell::RefCell, time::Duration};

use axum::http::StatusCode;
use futures_util::future::join_all;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};

use super::{Desk, Lead, SUMMARISE};

const END: &str = "UPDATE bots.runs SET ended_at = started_at, result = 'succeeded', \
    reason = 'completed' WHERE run = $1";

/// The row of the workstream, held as a change of the person holds it.
async fn held(pool: &PgPool, lead: &Lead) -> Transaction<'static, Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM workstreams.workstreams WHERE id = $1::uuid FOR UPDATE")
        .bind(lead.workstream.as_str())
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

/// Returns when a session of this database waits for a lock.
async fn one_waits(pool: &PgPool) {
    let waits = "SELECT EXISTS (SELECT 1 FROM pg_stat_activity \
        WHERE datname = current_database() AND wait_event_type = 'Lock')";
    for _ in 0..400 {
        if sqlx::query_scalar(waits).fetch_one(pool).await.unwrap() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("no session waits for a lock");
}

/// The status of a write that waits while the person does `change` to the run.
async fn overtaken(desk: &Desk, lead: &Lead, change: &str) -> StatusCode {
    let row = held(&desk.pool, lead).await;
    let person = async {
        one_waits(&desk.pool).await;
        let changed = sqlx::query(change).bind(lead.run).execute(&desk.pool);
        assert_eq!(changed.await.unwrap().rows_affected(), 1);
        row.rollback().await.unwrap();
    };
    let call = desk.calls(lead, SUMMARISE, json!({ "text": "Late." }));
    let ((status, _), ()) = tokio::join!(call, person);
    status
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_014_a_call_that_waits_writes_nothing_after_the_person_took_it_away(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    for (change, back) in [
        ("withdrawn = true", "withdrawn = false"),
        ("device_removed_at = now()", "device_removed_at = NULL"),
    ] {
        let set = |to| format!("UPDATE agent_threads.launches SET {to} WHERE launch_id = $1");
        let status = overtaken(&desk, &lead, &set(change)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{change}");
        let restored = sqlx::query(&set(back)).bind(lead.run).execute(&pool).await;
        restored.unwrap();
    }
    let status = overtaken(&desk, &lead, END).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "the run ended");
    assert_eq!(desk.get(&lead).await["summary"], Value::Null);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_013_the_end_of_a_run_waits_for_its_call(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    // The call stops at its last step, the audit entry, with its locks held.
    let mut audit = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE events.audit_log IN EXCLUSIVE MODE")
        .execute(&mut *audit)
        .await
        .unwrap();
    let person = async {
        one_waits(&pool).await;
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL lock_timeout = '200ms'")
            .execute(&mut *tx)
            .await
            .unwrap();
        let ended = sqlx::query(END).bind(lead.run).execute(&mut *tx).await;
        tx.rollback().await.unwrap();
        audit.rollback().await.unwrap();
        ended.map(|_| ()).map_err(|error| {
            let error = error.into_database_error().unwrap();
            error.code().unwrap().into_owned()
        })
    };
    let call = desk.calls(&lead, SUMMARISE, json!({ "text": "Done." }));
    let ((status, _), ended) = tokio::join!(call, person);
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ended, Err("55P03".to_owned()), "the lock was not free");
    let ended = sqlx::query(END).bind(lead.run).execute(&pool).await;
    assert_eq!(ended.unwrap().rows_affected(), 1);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k10_6_5_e_a_call_over_the_limit_waits_for_no_row(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let list = || desk.asked(lead.thread, json!({ "list": true }));
    for _ in 0..60 {
        assert_eq!(list().await.0, StatusCode::OK);
    }
    let row = held(&pool, &lead).await;
    // A call that waits for the row ends only with the limit of the route, as UNAVAILABLE.
    let (status, body) = list().await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    row.rollback().await.unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k10_6_5_e_the_ninth_call_in_progress_is_refused_at_once(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let row = held(&pool, &lead).await;
    // Two calls wait for the row and six for their turn. A ninth that also waited for a turn would
    // end after them; one that is refused ends first. An address has two token checks at a time, so
    // the calls start one after the other.
    let ends = RefCell::new(Vec::new());
    let calls = (1..=9_u32).map(|number| {
        let (desk, lead, ends) = (&desk, &lead, &ends);
        async move {
            tokio::time::sleep(Duration::from_millis(150) * number).await;
            let (status, body) = desk.asked(lead.thread, json!({ "list": true })).await;
            ends.borrow_mut().push((number, status, body));
        }
    });
    let release = async {
        while ends.borrow().is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        row.rollback().await.unwrap();
    };
    tokio::join!(join_all(calls), release);
    let ends = ends.into_inner();
    let (number, status, body) = &ends[0];
    assert_eq!(*number, 9, "{ends:?}");
    assert_eq!(*status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(*body, json!({ "error": "UNAVAILABLE" }));
}
