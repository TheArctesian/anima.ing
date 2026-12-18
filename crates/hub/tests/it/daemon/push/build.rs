//! K8 Section 4, R-897, ROL-051: the hub keeps the build that the newest batch reports.

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Daemons, PVE_01, cpu_batch, pushing_now, refusal};

fn signed(at: DateTime<Utc>, version: Option<&str>) -> Value {
    let mut batch = cpu_batch(PVE_01, at, 5.0);
    if let Some(version) = version {
        batch["daemonVersion"] = json!(version);
    }
    batch
}

async fn daemon_build(daemons: &Daemons) -> Value {
    let query = "query($id: ID!) { device(id: $id) { daemonVersion \
        daemonBuild { versionKnown commit architecture updater } } }";
    let answer: Value = daemons.operate(query, json!({ "id": PVE_01 })).await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["device"].clone()
}

const COMMIT: &str = "2f2b1b6490c3a1e5d7f8a9b0c1d2e3f4a5b6c7d8";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn r_897_the_build_of_the_newest_batch_is_served_and_a_bad_one_is_refused(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let mut batch = signed(now, None);
    batch["daemonBuild"] = json!({ "versionKnown": false, "architecture": "aarch64",
        "updater": "anima_os" });
    assert_eq!(daemons.push(&token, &batch).await.0, StatusCode::NO_CONTENT);
    let build = json!({ "versionKnown": false, "commit": null, "architecture": "aarch64",
        "updater": "ANIMA_OS" });
    let answer = daemon_build(&daemons).await;
    assert_eq!(
        answer["daemonBuild"], build,
        "ROL-051: no 0.1.0 for an unknown version"
    );
    assert_eq!(answer["daemonVersion"], Value::Null);

    daemons.clock.advance(TimeDelta::seconds(10));
    let later = now + TimeDelta::seconds(10);
    let mut bad = signed(later, Some("0.4.0"));
    bad["daemonBuild"] = json!({ "versionKnown": false, "architecture": "x86_64",
        "updater": "none" });
    assert_eq!(
        daemons.push(&token, &bad).await,
        (StatusCode::BAD_REQUEST, refusal("MALFORMED")),
        "a version that the build calls unknown"
    );
    assert_eq!(daemon_build(&daemons).await["daemonBuild"], build);

    let mut good = signed(later, Some("0.4.0"));
    good["daemonBuild"] = json!({ "versionKnown": true, "commit": COMMIT,
        "architecture": "x86_64", "updater": "a_later_word" });
    assert_eq!(daemons.push(&token, &good).await.0, StatusCode::NO_CONTENT);
    let answer = daemon_build(&daemons).await;
    assert_eq!(answer["daemonVersion"], json!("0.4.0"));
    assert_eq!(
        answer["daemonBuild"],
        json!({ "versionKnown": true, "commit": COMMIT, "architecture": "x86_64",
            "updater": "NONE" }),
        "an updater that the hub does not know is read as none"
    );

    // An older daemon sends only its version: the hub keeps no build for it.
    daemons.clock.advance(TimeDelta::seconds(10));
    let older = signed(later + TimeDelta::seconds(10), Some("0.4.0"));
    assert_eq!(daemons.push(&token, &older).await.0, StatusCode::NO_CONTENT);
    assert_eq!(daemon_build(&daemons).await["daemonBuild"], Value::Null);

    daemons.push(&token, &good).await;
    daemons.token_for(PVE_01).await;
    assert_eq!(
        daemon_build(&daemons).await["daemonBuild"],
        Value::Null,
        "a new token forgets the build"
    );
}
