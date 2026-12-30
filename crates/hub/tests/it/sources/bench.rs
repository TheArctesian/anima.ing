//! The time of one sync of a GitHub account with 500 repositories, 100 of them with a preview of
//! 100 KB, and of one sync of a Dawarich account with 10,000 points, against the loopback stub;
//! then of the next sync of each, when GitHub lists the same and Dawarich has 15 new points.
//! The release hub knows only the address of the real GitHub, so this runs in the test build:
//! `bun quality/bin/with-postgres.ts cargo test --release -p anima-hub --test it sources::bench -- --ignored --nocapture`
//! The processor time and the wall time hold the stub, which runs in the same process.

use std::time::{Duration, Instant};

use anima_hub::{
    engine::{
        files::Store,
        locations::{Seal, dawarich_intake},
        sealing_keys::SealingKeys,
    },
    work::projects,
};
use provider_dawarich::PER_PAGE;

use super::*;
use crate::{
    bench::{Statements, processor_ms},
    sources::stub::Reply,
};

const REPOSITORIES: usize = 500;
/// GitHub lists 100 repositories on a page, and answers for 100 nodes at once.
const LISTED: usize = 100;
/// Each fifth repository has an image of its own. With one for each, a run stops at `MAX_REQUESTS`.
const PREVIEW_EACH: usize = 5;
const PREVIEW_BYTES: usize = 100_000;
const FILES: usize = 300;
const POINTS: usize = 10_000;
const NEW_POINTS: usize = 15;
const FIRST_POINT: usize = 1_900_000_000;
const CONNECT_DAWARICH: &str =
    "mutation($input: DawarichInput!) { connectDawarich(input: $input) { id } }";

fn ok(body: &Value) -> Reply {
    Reply {
        status: 200,
        headers: Vec::new(),
        body: body.to_string(),
    }
}

/// A repository as GitHub lists it: with its links, about 6 KB.
fn repository(n: usize) -> Value {
    let name = format!("octo/repository-{n:03}");
    let mut one = json!({
        "id": n, "node_id": format!("R_{n}"), "name": format!("repository-{n:03}"),
        "full_name": name, "html_url": format!("https://github.com/{name}"),
        "default_branch": "main", "private": true, "archived": false, "fork": false,
        "description": "A repository of the benchmark", "pushed_at": "2030-05-01T10:00:00Z",
        "updated_at": "2030-05-01T10:00:00Z", "created_at": "2029-01-01T10:00:00Z",
        "stargazers_count": 3, "language": "Rust", "size": 2048,
    });
    for link in 0..75 {
        one[format!("link_{link}_url")] = json!(format!(
            "https://api.github.com/repos/{name}/link-{link}{{/id}}"
        ));
    }
    one
}

/// The answers of one run that differ by page: the listing, and which repositories have a preview.
fn script_listing(stub: &Stub) {
    let all: Vec<usize> = (1..=REPOSITORIES).collect();
    for page in all.chunks(LISTED) {
        let repositories: Vec<Value> = page.iter().map(|n| repository(*n)).collect();
        let listing = json!({ "total_count": REPOSITORIES, "repositories": repositories });
        stub.reply_once("GET", "/installation/repositories", ok(&listing));
        let nodes: Vec<Value> = page
            .iter()
            .map(|n| {
                json!({ "id": format!("R_{n}"), "usesCustomOpenGraphImage": n % PREVIEW_EACH == 0,
                    "openGraphImageUrl":
                        format!("https://repository-images.githubusercontent.com/{n}/image") })
            })
            .collect();
        let previews = json!({ "data": { "nodes": nodes } });
        stub.reply_once("POST", "/graphql", ok(&previews));
    }
}

/// The files, the deployments and the last commit of each repository, and the images.
fn script_repositories(stub: &Stub) {
    let mut image = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    image.resize(PREVIEW_BYTES, 0xA5);
    let mut tree: Vec<Value> = (0..FILES)
        .map(|k| {
            json!({ "path": format!("src/part-{}/file-{k}.rs", k / 12), "type": "blob",
                "mode": "100644", "size": 1200, "sha": format!("{k:040x}"),
                "url": format!("https://api.github.com/repos/octo/x/git/blobs/{k:040x}") })
        })
        .collect();
    tree.push(json!({ "path": "deploy/compose.yaml", "type": "blob", "mode": "100644" }));
    let tree = ok(&json!({ "sha": "abc", "tree": tree, "truncated": false }));
    let deployment =
        json!({ "id": 1, "environment": "Production", "creator": { "login": "octo" } });
    let deployments = ok(&Value::Array(vec![deployment; 5]));
    let commit = ok(&json!([{ "commit": { "committer": { "date": "2030-05-01T10:00:00Z" } } }]));
    for n in 1..=REPOSITORIES {
        let base = format!("/repos/octo/repository-{n:03}");
        stub.reply(&format!("{base}/git/trees/main"), tree.clone());
        stub.reply(&format!("{base}/deployments"), deployments.clone());
        stub.reply(&format!("{base}/commits"), commit.clone());
        if n % PREVIEW_EACH == 0 {
            stub.image(&format!("/{n}/image"), &image);
        }
    }
}

/// Pages of the points `from..to`, 10 seconds apart; the last page is not full.
fn script_points(stub: &Stub, from: usize, to: usize) {
    let points: Vec<Value> = (from..to)
        .map(|n| {
            json!({ "id": n, "timestamp": FIRST_POINT + n * 10,
                "latitude": format!("52.{n:06}"), "longitude": format!("4.{n:06}"),
                "accuracy": 12, "altitude": 3, "velocity": "36", "battery": 80,
                "tracker_id": "phone", "topic": "owntracks/anima/phone", "city": null,
                "country": null, "geodata": {}, "created_at": "2030-05-01T10:00:00Z" })
        })
        .collect();
    for page in points.chunks(PER_PAGE) {
        stub.reply_once("GET", "/api/v1/points", ok(&json!(page)));
    }
    if points.len().is_multiple_of(PER_PAGE) {
        stub.reply_once("GET", "/api/v1/points", ok(&json!([])));
    }
}

struct Both {
    kit: Kit,
    github: SourceAccountId,
    dawarich: SourceAccountId,
    _keys: tempfile::TempDir,
}

/// A hub with both sources, and an account of each that has read nothing yet.
async fn both(pool: &PgPool) -> Both {
    set_operator(pool).await;
    let stub = Stub::start(pool).await;
    let policy = AddressPolicy::default().allowing_loopback();
    let transport = Transport::to_stub(stub.base.clone(), policy).unwrap();
    let keys = tempfile::tempdir().unwrap();
    let sealing = SealingKeys::open(Some(keys.path()), b"credential").unwrap();
    let registry = Registry::new(
        vec![provider_github::DECLARATION, provider_dawarich::DECLARATION],
        vec![
            projects::intake(),
            dawarich_intake(Seal::new(sealing.clone())),
        ],
    );
    let reach = Reach::new(registry, transport);
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    let parts = Dependencies {
        sources: reach.clone(),
        files: Store::in_folder(None, sealing),
        ..dependencies(pool, clock, Bus::new(16))
    };
    let hub = Hub::serving(pool, parts);
    let token = hub.token().await;
    let kit = Kit {
        pool: pool.clone(),
        hub,
        token,
        stub,
        intake: StubIntake::default(),
        reach,
    };
    // With Projects off, the connection of GitHub starts no run of its own.
    let (_, github) = kit.connect().await;
    set_projects(pool, true).await;
    let dawarich = connect_dawarich(&kit).await;
    Both {
        kit,
        github,
        dawarich,
        _keys: keys,
    }
}

/// Connects with no point to read, and waits for the run that the connection starts.
async fn connect_dawarich(kit: &Kit) -> SourceAccountId {
    kit.stub.reply("/api/v1/points", ok(&json!([])));
    let base = kit.stub.base.as_str().trim_end_matches('/');
    let input = json!({ "input": { "label": "Home", "baseUrl": base, "apiKey": "synthetic-key" } });
    let connected = kit
        .hub
        .post(Some(&kit.token), CONNECT_DAWARICH, input)
        .await;
    let id: SourceAccountId = connected["data"]["connectDawarich"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("connect failed: {connected}"))
        .parse()
        .unwrap();
    let ended = "SELECT count(*) FROM sources.sync_runs WHERE account_id = $1 AND outcome = 'ok'";
    for _ in 0..200 {
        let runs: i64 = sqlx::query_scalar(ended)
            .bind(id)
            .fetch_one(&kit.pool)
            .await
            .unwrap();
        if runs > 0 {
            return id;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the first run of Dawarich did not end");
}

/// One run: its time in milliseconds, with its requests, statements and processor time printed.
async fn sync(kit: &Kit, account: SourceAccountId, name: &str) -> f64 {
    let requests = kit.stub.paths().len();
    let statements = Statements::counting();
    let processor = processor_ms();
    let started = Instant::now();
    assert_eq!(kit.run(account).await, Some(Outcome::Ok), "{name}");
    let took = started.elapsed().as_secs_f64() * 1000.0;
    println!("METRIC {name} {took:.1} ms");
    println!("METRIC {name}.cpu {:.0} ms", processor_ms() - processor);
    println!("METRIC {name}.statements {} count", statements.taken());
    println!(
        "METRIC {name}.requests {} count",
        kit.stub.paths().len() - requests
    );
    took
}

async fn counted(pool: &PgPool, table: &str) -> usize {
    let count: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(pool)
        .await
        .unwrap();
    usize::try_from(count).unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
#[ignore = "a benchmark; run it alone and in release form"]
async fn src_005_bench_a_sync_of_500_repositories_and_10_000_points(pool: PgPool) {
    let both = both(&pool).await;
    let (kit, stub) = (&both.kit, &both.kit.stub);
    script_repositories(stub);

    script_listing(stub);
    script_points(stub, 0, POINTS);
    let first = sync(kit, both.github, "SourceSync.github").await
        + sync(kit, both.dawarich, "SourceSync.dawarich").await;
    println!("METRIC SourceSync.both {first:.1} ms");
    assert_eq!(counted(&pool, "projects.repositories").await, REPOSITORIES);
    assert_eq!(
        counted(&pool, "projects.repository_previews").await,
        REPOSITORIES / PREVIEW_EACH
    );
    assert_eq!(counted(&pool, "locations.sample").await, POINTS);

    // The hub asks from one second before its last point, so that point comes again.
    script_listing(stub);
    script_points(stub, POINTS - 1, POINTS + NEW_POINTS);
    let again = sync(kit, both.github, "SourceSync.github.again").await
        + sync(kit, both.dawarich, "SourceSync.dawarich.again").await;
    println!("METRIC SourceSync.both.again {again:.1} ms");
    assert_eq!(
        counted(&pool, "locations.sample").await,
        POINTS + NEW_POINTS
    );
}
