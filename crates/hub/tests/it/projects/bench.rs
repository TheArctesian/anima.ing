//! The time of one round of the poller of followed application sources: 50 applications, each from
//! a repository of its own whose branch did not move, against the loopback GitHub that answers at
//! once, and again with 100 ms for each answer.
//! The release hub knows only the address of the real GitHub, so this runs in the test build:
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --test it projects::bench -- --ignored --nocapture`

use std::time::{Duration, Instant};

use uuid::Uuid;

use super::{forge::sha, github::files, *};
use crate::{
    bench::{Statements, processor_ms},
    containers::bench::report,
    sources::stub::Reply,
};

const FOLLOWED: usize = 50;
const ROUNDS: u32 = 30;
const PVE_01: &str = "0190a000-0000-7000-8002-000000000001";
const UNCHECKED: &str =
    "SELECT count(*) FROM projects.application_sources WHERE checked_at IS NULL";

/// Fifty repositories, each with an installed application that follows its branch `main`.
async fn follow(kit: &Kit) {
    let account = kit.connect().await;
    let repositories: Vec<Repo> = (1u64..)
        .take(FOLLOWED)
        .map(|n| Repo::new(n, &format!("octo/stack-{n:02}")))
        .collect();
    let head = json!([{ "sha": sha(7), "html_url": "https://github.com/octo/x/commit/x",
        "commit": { "message": "Deploy",
            "author": { "name": "octo", "date": "2030-05-01T10:00:00Z" },
            "committer": { "name": "octo", "date": "2030-05-01T10:00:00Z" } },
        "author": null, "parents": [] }]);
    for repository in &repositories {
        files(&kit.stub, &repository.full_name, &[], &[]);
        let commits = Reply {
            status: 200,
            headers: Vec::new(),
            body: head.to_string(),
        };
        kit.stub
            .reply(&format!("/repos/{}/commits", repository.full_name), commits);
    }
    list(&kit.stub, &repositories);
    assert_eq!(kit.run(account).await, Some(Outcome::Ok));
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM projects.repositories")
        .fetch_all(&kit.pool)
        .await
        .unwrap();
    assert_eq!(ids.len(), FOLLOWED);
    for repository in ids {
        let application = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO jobs.application_machines (application_id, device_id, history_known) \
             VALUES ($1, $2::uuid, true)",
        )
        .bind(application)
        .bind(PVE_01)
        .execute(&kit.pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO projects.application_sources (application_id, device_id, repository_id, \
             path, branch, follow, commit_sha, updated_at) \
             VALUES ($1, $2::uuid, $3, 'deploy/compose.yaml', 'main', 'auto', $4, now())",
        )
        .bind(application)
        .bind(PVE_01)
        .bind(repository)
        .bind(sha(7))
        .execute(&kit.pool)
        .await
        .unwrap();
    }
}

/// The first round of a poller, which starts at once: until each source is checked.
async fn round(kit: &Kit) -> Duration {
    sqlx::query("UPDATE projects.application_sources SET checked_at = NULL")
        .execute(&kit.pool)
        .await
        .unwrap();
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    let following = projects::Following {
        db: kit.pool.clone(),
        bus: Bus::new(16),
        clock: clock.clone(),
        vault: test_vault(),
        scheduling: kit.scheduling(clock),
    };
    let reads = kit.stub.gets().len();
    let started = Instant::now();
    let poller = projects::follow_sources(following);
    // The last check is written after the last read of GitHub, so the database is asked only then.
    while kit.stub.with(|s| s.seen.len()) < reads + FOLLOWED {
        assert!(started.elapsed() < Duration::from_mins(1), "never all read");
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    loop {
        let left: i64 = sqlx::query_scalar(UNCHECKED)
            .fetch_one(&kit.pool)
            .await
            .unwrap();
        if left == 0 {
            break;
        }
        assert!(started.elapsed() < Duration::from_mins(1), "{left} left");
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let took = started.elapsed();
    poller.abort();
    took
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
#[ignore = "a benchmark; run it alone and in release form"]
async fn host_039_bench_a_round_over_50_followed_sources(pool: PgPool) {
    let kit = kit(&pool).await;
    follow(&kit).await;
    round(&kit).await;

    let processor = processor_ms();
    let mut rounds = Vec::new();
    for _ in 0..ROUNDS {
        rounds.push(round(&kit).await);
    }
    let processor = (processor_ms() - processor) / f64::from(ROUNDS);
    report("FollowRound", rounds);
    println!("METRIC FollowRound.cpu {processor:.1} ms");

    let statements = Statements::counting();
    round(&kit).await;
    // Without the reset of this benchmark and its last look, or a few looks.
    println!(
        "METRIC FollowRound.statements {} count",
        statements.taken().saturating_sub(2)
    );
    drop(statements);

    kit.stub.with(|s| s.delay = Duration::from_millis(100));
    report(
        "FollowRound.github_100ms",
        vec![round(&kit).await, round(&kit).await, round(&kit).await],
    );
    let problems: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM projects.application_sources \
         WHERE problem IS NOT NULL OR pending_sha IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(problems, 0, "each branch was read and had not moved");
}
