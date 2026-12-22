//! The time of the pull requests tab (`ForgePullRequests`, its first 20) of a repository with 100 open
//! pull requests, through the router and the live reads, against the loopback GitHub: with nothing held
//! and an answer at once, the same with 100 ms for each answer of GitHub, and again at once,
//! when the hub holds every answer but the list, whose 1.6 MB are over its limit for one answer.
//! The release hub knows only the address of the real GitHub, so this runs in the test build:
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --test it forge::bench -- --ignored --nocapture`

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    Forge, forge,
    merges::{clean, methods},
    pull, sha,
};
use crate::containers::bench::{document, report};

const PULLS: u64 = 100;
const SHOWN: usize = 20;
/// The list, and the pull request, its check runs and its status for each row. `live_reads` leaves out the
/// settings of the repository.
const READS: usize = 1 + 3 * SHOWN;
/// Longer than the longest time that an answer stays fresh (`SETTINGS`, 600 s).
const ALL_STALE: i64 = 601;

/// GitHub repeats the whole repository in `head` and in `base`: an entry of this list has about 17 KB, by assumption near a real one.
fn full_size(mut one: Value) -> Value {
    let links: serde_json::Map<String, Value> = (0..90)
        .map(|n| {
            (
                format!("link_{n}_url"),
                json!(format!(
                    "https://api.github.com/repos/octo/widgets/link-{n}{{/id}}"
                )),
            )
        })
        .collect();
    for side in ["head", "base"] {
        one[side]["repo"]["links"] = Value::Object(links.clone());
    }
    one["body"] = json!("What this change does and why.\n".repeat(60));
    one
}

fn answers(forge: &Forge) {
    methods(forge);
    let pulls = (1..=PULLS).map(|n| full_size(pull(n, "open"))).collect();
    forge.ok("/pulls", &Value::Array(pulls));
    for n in 1..=PULLS {
        forge.ok(&format!("/pulls/{n}"), &full_size(clean(n)));
        let runs: Vec<Value> = (0..20)
            .map(|k| json!({ "name": format!("check {k}"), "status": "completed", "conclusion": "success" }))
            .collect();
        forge.ok(
            &format!("/commits/{}/check-runs", sha(n)),
            &json!({ "total_count": runs.len(), "check_runs": runs }),
        );
        forge.ok(
            &format!("/commits/{}/status", sha(n)),
            &json!({ "state": "pending", "total_count": 0, "statuses": [] }),
        );
    }
}

/// `rounds` answers, each `later` seconds after the one before, and the most requests to GitHub for one of them.
async fn time(forge: &Forge, (name, rounds): (&str, usize), later: i64) {
    let document = document("ForgePullRequests");
    let (mut samples, mut most) = (Vec::new(), 0);
    for _ in 0..rounds {
        forge.clock.advance(later);
        let before = forge.live_reads();
        let started = Instant::now();
        let answer = forge.ask(&document, json!({ "state": "OPEN" })).await;
        samples.push(started.elapsed());
        let page = &answer["data"]["pullRequests"];
        let rows = page["edges"]
            .as_array()
            .unwrap_or_else(|| panic!("{answer}"));
        assert_eq!(rows.len(), SHOWN);
        assert!(
            rows.iter().all(|row| {
                row["node"]["checks"]["passed"] == 20
                    && row["node"]["mergeability"]["state"] == "CLEAN"
            }),
            "{answer}"
        );
        assert_eq!(page["pageInfo"]["hasNextPage"], true);
        let spent = forge.live_reads() - before;
        assert!(spent <= READS, "{name}: {spent}");
        most = most.max(spent);
    }
    report(name, samples);
    println!("METRIC {name}.github_requests {most} count");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
#[ignore = "a benchmark; run it alone and in release form"]
async fn prj_031_bench_the_pull_requests_of_a_repository(pool: PgPool) {
    let forge = forge(&pool).await;
    answers(&forge);
    time(&forge, ("ForgePullRequests.warm_up", 3), ALL_STALE).await;
    time(&forge, ("ForgePullRequests", 30), ALL_STALE).await;
    time(&forge, ("ForgePullRequests.again", 30), 0).await;
    forge
        .kit
        .stub
        .with(|s| s.delay = Duration::from_millis(100));
    time(&forge, ("ForgePullRequests.github_100ms", 2), ALL_STALE).await;
}
