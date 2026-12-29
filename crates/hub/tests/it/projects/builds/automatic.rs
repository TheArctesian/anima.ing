//! A5b (PRO-010, PRO-021). A decision only, in the isolated test database.
//! The authorization and current default head are synthetic trusted inputs.
//! Each operator review names a fixed recipe revision. Only current
//! imported rows are compared. Replacement and restoration under the same
//! identifiers require separate continuity evidence.
//! No webhook, provider status, queue entry or real permission.
mod recovery;
mod reimport;
mod statement;

use super::{PgPool, Repo, Uuid, kit, list};
use sqlx::{PgConnection, Postgres, Transaction};
use std::time::Duration;

#[derive(Clone, Copy)]
enum Signal {
    Push,
    Poll,
}

#[derive(Clone)]
struct Candidate {
    project: Uuid,
    repository: Uuid,
    account: Uuid,
    revision: Uuid,
    recipe_revision: Uuid,
    commit: String,
    target: &'static str,
}

async fn fixture(pool: &PgPool) -> Candidate {
    imported(&kit(pool).await).await
}

async fn imported(kit: &crate::projects::Kit) -> Candidate {
    let pool = &kit.pool;
    let account = kit.connect().await;
    let mut repo = Repo::new(1, "me/source");
    repo.private = false;
    list(&kit.stub, &[repo]);
    kit.run(account).await;
    let project = kit.project("source").await;
    sqlx::raw_sql(statement::SETUP).execute(pool).await.unwrap();
    Candidate {
        project: project["id"].as_str().unwrap().parse().unwrap(),
        repository: project["repositories"][0]["id"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap(),
        account: account.into(),
        recipe_revision: sqlx::query_scalar("SELECT recipe_revision FROM decision_review")
            .fetch_one(pool)
            .await
            .unwrap(),
        revision: sqlx::query_scalar("SELECT revision FROM decision_review")
            .fetch_one(pool)
            .await
            .unwrap(),
        commit: "ab".repeat(20),
        target: "linux-x86_64",
    }
}

async fn eligible(
    tx: &mut Transaction<'_, Postgres>,
    c: &Candidate,
) -> Option<chrono::DateTime<chrono::Utc>> {
    sqlx::query_scalar(statement::ELIGIBLE)
        .bind(c.project)
        .bind(c.repository)
        .bind(c.account)
        .bind(c.revision)
        .bind(&c.commit)
        .bind(c.target)
        .bind(c.recipe_revision)
        .fetch_optional(&mut **tx)
        .await
        .unwrap()
}

async fn decide(tx: &mut Transaction<'_, Postgres>, c: &Candidate, signal: Signal) -> Option<Uuid> {
    let until = eligible(tx, c).await?;
    let kind = match signal {
        Signal::Push => "push",
        Signal::Poll => "poll",
    };
    sqlx::query_scalar(statement::RECORD)
        .bind(c.revision)
        .bind(c.repository)
        .bind(until)
        .bind(kind)
        .fetch_optional(&mut **tx)
        .await
        .unwrap()
}

async fn finish(mut tx: Transaction<'_, Postgres>, pid: i32, commit: bool) {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if sqlx::query_scalar::<_, bool>("SELECT pg_backend_pid()=ANY(pg_blocking_pids($1))")
                .bind(pid)
                .fetch_one(&mut *tx)
                .await
                .unwrap()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the second decision must wait for the first");
    if commit {
        tx.commit().await.unwrap();
    } else {
        tx.rollback().await.unwrap();
    }
}

async fn backend(db: &mut PgConnection) -> i32 {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5b_concurrent_push_and_poll_share_the_committed_decision(pool: PgPool) {
    let c = fixture(&pool).await;
    let mut first = pool.begin().await.unwrap();
    let mut second = pool.begin().await.unwrap();
    let pid = backend(&mut second).await;
    let draft = decide(&mut first, &c, Signal::Push).await.unwrap();
    let ((), poll) = tokio::join!(
        finish(first, pid, true),
        decide(&mut second, &c, Signal::Poll)
    );
    assert_eq!(poll, Some(draft));
    second.commit().await.unwrap();
    let mut replay = pool.begin().await.unwrap();
    assert_eq!(decide(&mut replay, &c, Signal::Push).await, Some(draft));
    assert_eq!(decide(&mut replay, &c, Signal::Poll).await, Some(draft));
    replay.commit().await.unwrap();
    stored(&pool, draft, "push").await;
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5b_rollback_leaves_the_decision_to_the_waiting_signal(pool: PgPool) {
    let c = fixture(&pool).await;
    let mut first = pool.begin().await.unwrap();
    let mut second = pool.begin().await.unwrap();
    let pid = backend(&mut second).await;
    let aborted = decide(&mut first, &c, Signal::Poll).await.unwrap();
    let ((), push) = tokio::join!(
        finish(first, pid, false),
        decide(&mut second, &c, Signal::Push)
    );
    let committed = push.unwrap();
    assert_ne!(committed, aborted);
    second.commit().await.unwrap();
    stored(&pool, committed, "push").await;
}

async fn stored(pool: &PgPool, expected: Uuid, kind: &str) {
    let rows: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT receipt, first_signal FROM decision_receipt")
            .fetch_all(pool)
            .await
            .unwrap();
    assert_eq!(rows, [(expected, kind.to_owned())]);
    assert!(
        !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT FROM jobs.jobs)
        OR EXISTS(SELECT FROM jobs.source_build_submissions)"
        )
        .fetch_one(pool)
        .await
        .unwrap()
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5b_private_source_committed_during_wait_prevents_a_decision(pool: PgPool) {
    let c = fixture(&pool).await;
    let mut owner = pool.begin().await.unwrap();
    sqlx::query("UPDATE projects.repositories SET private=true")
        .execute(&mut *owner)
        .await
        .unwrap();
    let mut next = pool.begin().await.unwrap();
    let pid = backend(&mut next).await;
    let ((), held) = tokio::join!(
        finish(owner, pid, true),
        decide(&mut next, &c, Signal::Push)
    );
    assert!(held.is_none());
    next.commit().await.unwrap();
    assert!(
        !sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT FROM decision_receipt)")
            .fetch_one(&pool)
            .await
            .unwrap()
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5b_only_exact_current_evidence_permits_a_decision_or_replay(pool: PgPool) {
    let c = fixture(&pool).await;
    refused(&pool, &c).await;
    let mut tx = pool.begin().await.unwrap();
    let receipt = decide(&mut tx, &c, Signal::Poll).await.unwrap();
    tx.commit().await.unwrap();
    refused(&pool, &c).await;

    let mut tx = pool.begin().await.unwrap();
    let revision = Uuid::now_v7();
    sqlx::query("UPDATE decision_review SET revision=$1")
        .bind(revision)
        .execute(&mut *tx)
        .await
        .unwrap();
    // The original revision is gone. Even the new one cannot claim the old receipt.
    assert!(decide(&mut tx, &c, Signal::Push).await.is_none());
    assert!(
        decide(&mut tx, &Candidate { revision, ..c }, Signal::Poll)
            .await
            .is_none()
    );
    tx.commit().await.unwrap();
    stored(&pool, receipt, "poll").await;
}

async fn refused(pool: &PgPool, c: &Candidate) {
    for change in [
        "UPDATE extensions.switches SET is_on=false WHERE key='projects'",
        "UPDATE decision_review SET enabled=false",
        "UPDATE projects.repositories SET fork=true",
        "UPDATE projects.repositories SET archived=true",
        "UPDATE projects.repositories SET private=true",
        "UPDATE projects.repositories SET left_out_at=now()",
        "UPDATE projects.repositories SET gone_at=now()",
        "UPDATE projects.repositories SET default_branch='other'",
        "UPDATE projects.repositories SET external_id='2'",
        "UPDATE projects.repositories SET full_name='new/source'",
        "UPDATE sources.accounts SET paused_at=now()",
        "UPDATE sources.accounts SET instance_key='other'",
        "UPDATE sources.accounts SET credential_id=NULL",
        "UPDATE decision_review SET tenant=2",
        "UPDATE decision_review SET forge_instance='other'",
        "UPDATE decision_review SET recipe_revision=gen_random_uuid()",
        "UPDATE decision_review SET recipe='other'",
        "UPDATE observed_head SET account_id=gen_random_uuid()",
        "UPDATE observed_head SET default_branch='other'",
        "UPDATE observed_head SET valid_until='infinity'",
        "UPDATE observed_head SET sha=repeat('bc',20)",
        "UPDATE observed_head SET valid_until=clock_timestamp()",
        "DELETE FROM observed_head",
    ] {
        let mut tx = pool.begin().await.unwrap();
        let result = sqlx::query(change).execute(&mut *tx).await.unwrap();
        assert_eq!(result.rows_affected(), 1, "{change}");
        assert!(decide(&mut tx, c, Signal::Push).await.is_none(), "{change}");
        tx.rollback().await.unwrap();
    }
    wrong_candidate(pool, c).await;
}

async fn wrong_candidate(pool: &PgPool, c: &Candidate) {
    let mut tx = pool.begin().await.unwrap();
    for candidate in [
        Candidate {
            project: Uuid::now_v7(),
            ..c.clone()
        },
        Candidate {
            repository: Uuid::now_v7(),
            ..c.clone()
        },
        Candidate {
            account: Uuid::now_v7(),
            ..c.clone()
        },
        Candidate {
            commit: "cd".repeat(20),
            ..c.clone()
        },
        Candidate {
            target: "linux-aarch64",
            ..c.clone()
        },
        Candidate {
            revision: Uuid::now_v7(),
            ..c.clone()
        },
    ] {
        assert!(decide(&mut tx, &candidate, Signal::Poll).await.is_none());
    }
    tx.rollback().await.unwrap();
}
