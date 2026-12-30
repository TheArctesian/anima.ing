//! The speech server of voice control in a model report (`contracts/compute/voice-models.md`, Section 3).

use super::*;

const SPEECH: &str = "0192f6aa-0000-7000-8000-000000000009";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn voc_044_a_report_with_a_speech_server_keeps_each_server(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let copy = downloaded(&work, &token).await;
    let mut report = loaded(&copy, "ready", "b8200");
    let model = &mut report["result"]["model"];
    let installed = model["installed"].as_array_mut().expect("a list");
    installed.push(json!({ "runtime": "anima_speech", "version": "v1", "backend": "cpu" }));
    let servers = model["servers"].as_array_mut().expect("a list");
    servers.push(
        json!({ "server": SPEECH, "runtime": "anima_speech", "state": "ready",
        "models": [{ "copy": SPEECH, "state": "ready", "reservedBytes": 4096, "idleSeconds": 900,
            "pinned": true, "usedSecondsAgo": 0 }] }),
    );
    model_report(&work, &token, &report).await;

    let kept: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT runtime, version FROM compute.server_runtimes ORDER BY runtime")
            .fetch_all(&pool)
            .await
            .expect("the servers");
    let named = |runtime: &str, version: &str| (runtime.to_owned(), Some(version.to_owned()));
    assert_eq!(
        kept,
        [named("anima_speech", "v1"), named("llama_server", "b8200")]
    );
}
