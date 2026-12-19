//! A5f, OD-W63. A model of the proposed restore guard, not production code. The fence, the
//! checks and each step are test SQL and test code that act on actual restricted roles.
//! Delete these tests when the tests of the guard's own implementation land. The model
//! assumes no live writer, trigger or dispatch, one installation in the cluster, and hub
//! processes and supervisors that are already stopped. It fences the old database, restores
//! into a closed one, verifies with this build and then reopens the database while the
//! private store stays held. No runtime login reads a private job, and clients from before
//! private jobs see what they saw before the store existed.

mod clients;
mod cluster;
mod partial;
mod refusals;

use anima_hub::fleet::events::check_runtime_role;
use sqlx::{Connection as _, PgConnection, PgPool};
use uuid::Uuid;

use clients::Clients;
use cluster::{
    Site, code, codes, dump, epoch, eventually, execute, fence_check, fenced, options, pool_as,
    refused, restore, restore_check,
};

/// Each refuses a runtime login (42501): reads, the summary, emptying and new objects.
const PRIVATE: [&str; 5] = [
    "SELECT count(*) FROM private_builds.continuity",
    "SELECT count(*) FROM private_builds.consumed",
    "SELECT * FROM private_builds.summary(NULL, NULL)",
    "TRUNCATE private_builds.results",
    "CREATE TABLE private_builds.unexpected (id int)",
];

/// The exact summaries the owner could read for the fixture's own reviewer and handle.
const SUMMARY: &str = "SELECT count(*) FROM private_builds.consumed d, \
    private_builds.summary(d.reviewer, d.handle)";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5f_private_jobs_stay_denied_from_the_fence_through_reopening(pool: PgPool) {
    let site = Site::new(&pool).await;
    let clients = Clients::enrol(&pool, &site).await;
    let old = open_store(&pool).await;
    slot_holds_the_fence(&pool).await;
    fence(&pool, &site).await;
    let archive = site.file("store.dump");
    let dumped = dump(None, &site.source, &archive, &[]);
    assert!(dumped.status.success(), "{dumped:?}");
    let restored = restore_closed(&pool, &site).await;
    hold(&restored, old).await;
    verify(&restored, &site, &clients, old).await;
    reopen(&restored, &site, &clients, old).await;
    restored.close().await;
    site.remove(&pool).await;
}

async fn count(pool: &PgPool, query: &str) -> i64 {
    sqlx::query_scalar(query).fetch_one(pool).await.unwrap()
}

/// The A5e store with one result that its summary serves, so the archive holds an open store.
/// Its epoch is the one the restore must replace.
async fn open_store(pool: &PgPool) -> Uuid {
    super::isolated(pool).await;
    execute(
        pool,
        "UPDATE private_builds.continuity SET held = false, older_readers_fenced = true;
        UPDATE private_builds.standing SET eligible = true;",
    )
    .await;
    assert_eq!(count(pool, SUMMARY).await, 1);
    epoch(pool).await
}

/// A replication slot holds the fence until it is dropped. Only this test reads the fence, so
/// the slot, which the whole cluster sees, affects no other test.
async fn slot_holds_the_fence(pool: &PgPool) {
    let slot = format!("anima_test_{}", Uuid::now_v7().simple());
    execute(
        pool,
        &format!("SELECT pg_create_physical_replication_slot('{slot}')"),
    )
    .await;
    let held = fence_check(pool).await;
    execute(pool, &format!("SELECT pg_drop_replication_slot('{slot}')")).await;
    assert!(
        held.contains(&("replication_slot".to_owned(), slot)),
        "{held:?}"
    );
}

/// Revoking CONNECT leaves a live session open, so the fence also ends it and proves that
/// the old login cannot reconnect.
async fn fence(pool: &PgPool, site: &Site) {
    let older = pool_as(Some(&site.hub), &site.source).await;
    let jobs = "SELECT count(*) FROM jobs.jobs";
    assert_eq!(count(&older, jobs).await, 2);
    assert_eq!(
        codes(&fence_check(pool).await),
        ["open_session", "reader_connect"]
    );
    let source = site.quoted_source();
    execute(
        pool,
        &format!("REVOKE CONNECT, TEMPORARY ON DATABASE {source} FROM PUBLIC, anima_runtime"),
    )
    .await;
    assert_eq!(count(&older, jobs).await, 2);
    let open = fence_check(pool).await;
    assert!(
        !open.is_empty()
            && open
                .iter()
                .all(|row| *row == ("open_session".to_owned(), site.hub.clone())),
        "{open:?}"
    );
    execute(
        pool,
        &format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
            WHERE datname = current_database() AND usename = '{}'",
            site.hub
        ),
    )
    .await;
    fenced(pool).await;
    older.close().await;
    refused(&site.hub, &site.source).await;
}

/// No runtime login reaches the destination before, during or after the restore.
async fn restore_closed(pool: &PgPool, site: &Site) -> PgPool {
    let restored = site.create_restored(pool).await;
    let logins = [&site.hub, &site.check];
    for role in logins {
        refused(role, &site.restored).await;
    }
    // A catalog lock stops the restore at its first CREATE until the logins have been tried.
    let mut holder = PgConnection::connect_with(&options(None, &site.restored))
        .await
        .unwrap();
    let mut pause = holder.begin().await.unwrap();
    sqlx::query("LOCK TABLE pg_catalog.pg_namespace IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *pause)
        .await
        .unwrap();
    let running = restore(&site.restored, &site.file("store.dump"), &[])
        .spawn()
        .unwrap();
    eventually(
        &restored,
        "SELECT EXISTS (SELECT FROM pg_stat_activity WHERE datname = current_database() \
            AND application_name = 'pg_restore' AND wait_event_type = 'Lock')",
    )
    .await;
    for role in logins {
        refused(role, &site.restored).await;
    }
    pause.commit().await.unwrap();
    let finished = running.wait_with_output().unwrap();
    assert!(finished.status.success(), "{finished:?}");
    for role in logins {
        refused(role, &site.restored).await;
    }
    restored
}

/// The archive restores the store as it was, open. The guard holds it and replaces the epoch,
/// so no decision from before the restore is served again.
async fn hold(restored: &PgPool, old: Uuid) {
    assert_eq!(count(restored, SUMMARY).await, 1);
    let open = restore_check(restored, &[], old).await;
    assert_eq!(codes(&open), ["continuity_not_held", "epoch_not_replaced"]);
    execute(
        restored,
        "UPDATE private_builds.continuity \
        SET held = true, older_readers_fenced = false, epoch = gen_random_uuid()",
    )
    .await;
    let held = restore_check(restored, &[], old).await;
    assert!(held.is_empty(), "{held:?}");
    assert_eq!(count(restored, SUMMARY).await, 0);
}

/// This build checks the restore through its own login while the hub login stays refused.
async fn verify(restored: &PgPool, site: &Site, clients: &Clients, old: Uuid) {
    let (database, check) = (&site.restored, &site.check);
    execute(
        restored,
        &format!("GRANT CONNECT ON DATABASE {database} TO {check}"),
    )
    .await;
    let extra = restore_check(restored, &[check], old).await;
    assert_eq!(extra, [("extra_connect".to_owned(), check.clone())]);
    refused(&site.hub, database).await;
    let verifier = pool_as(Some(check), database).await;
    check_runtime_role(&verifier).await.unwrap();
    denied(&verifier).await;
    clients.unchanged(&verifier).await;
    verifier.close().await;
    execute(
        restored,
        &format!("REVOKE CONNECT ON DATABASE {database} FROM {check}; DROP ROLE {check}"),
    )
    .await;
}

/// The database reopens to runtime logins with the store still held. A client that
/// reconnects cannot find, count, stop or export a private job.
async fn reopen(restored: &PgPool, site: &Site, clients: &Clients, old: Uuid) {
    let database = &site.restored;
    execute(
        restored,
        &format!("GRANT CONNECT ON DATABASE {database} TO anima_runtime"),
    )
    .await;
    let open = restore_check(restored, &[&site.hub], old).await;
    assert!(open.is_empty(), "{open:?}");
    let reader = pool_as(Some(&site.hub), database).await;
    check_runtime_role(&reader).await.unwrap();
    denied(&reader).await;
    clients.unchanged(&reader).await;
    reader.close().await;
    let export = site.file("reader.dump");
    let exported = dump(
        Some(&site.hub),
        database,
        &export,
        &["--schema=private_builds"],
    );
    let error = String::from_utf8_lossy(&exported.stderr);
    assert!(!exported.status.success(), "{exported:?}");
    assert!(
        error.contains("permission denied for schema private_builds"),
        "{error}"
    );
    // Even a later reopening of the store itself serves no decision from before the restore.
    execute(
        restored,
        "UPDATE private_builds.continuity SET held = false, older_readers_fenced = true",
    )
    .await;
    assert_eq!(count(restored, SUMMARY).await, 0);
}

async fn denied(pool: &PgPool) {
    for statement in PRIVATE {
        let error = sqlx::raw_sql(statement).execute(pool).await.unwrap_err();
        assert_eq!(code(&error).as_deref(), Some("42501"), "{statement}");
    }
}
