//! The pull of a speech model goes only to a machine that says that it takes its format (VOC-022; K11 Section 3).

use super::*;

const VALIDATE: &str = "mutation($id: ID!) { validateModelCopy(id: $id) { id } }";
const MODEL: &str = "qwen3:8b-q4_k_m";

/// The one model of the library as a speech model, and a machine that the hub knows.
async fn ready(pool: &sqlx::PgPool, claim: &Value) -> (Work, String) {
    seed_library(pool).await;
    sqlx::query("UPDATE compute.variants SET format = 'onnx_transducer'")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("UPDATE compute.variant_files SET path = 'encoder.int8.onnx'")
        .execute(pool)
        .await
        .unwrap();
    let work = Work::new(pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let (status, _) = work.claim(&token, claim).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "the hub learns the machine");
    crate::jobs::model::hardware(&work).await;
    (work, token)
}

fn hearing() -> Value {
    let mut claim = model_claim(&json!([]));
    claim["modelFormats"] = json!(["gguf", "onnx_transducer", "a_later_word"]);
    claim
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn voc_022_an_older_machine_is_not_asked_for_a_speech_model(pool: sqlx::PgPool) {
    let (work, _) = ready(&pool, &model_claim(&json!([]))).await;
    let refused = pull(&work, MODEL).await;
    assert_eq!(
        refused["errors"][0]["extensions"]["code"], "VALIDATION",
        "{refused}"
    );
    assert!(refused.to_string().contains("Apple silicon"), "{refused}");
    assert_eq!(copies(&work).await, Vec::<Value>::new());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn voc_022_a_machine_that_hears_gets_the_pull_and_an_older_claim_does_not(
    pool: sqlx::PgPool,
) {
    let (work, token) = ready(&pool, &hearing()).await;
    let asked = pull(&work, MODEL).await;
    let copy = asked["data"]["pullModel"]["id"].clone();
    assert!(copy.is_string(), "{asked}");

    // The daemon went back to an older version after the person asked.
    let (status, _) = work.claim(&token, &model_claim(&json!([]))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, install) = work.claim(&token, &hearing()).await;
    assert_eq!(status, StatusCode::OK, "{install}");
    assert_eq!(
        install["type"], "runtime_install",
        "the program comes first"
    );
    assert_eq!(
        install["parameters"],
        json!({ "runtime": "anima_speech", "version": "v1", "backend": "cpu" })
    );
    for (state, extra) in [
        ("preparing", json!({})),
        ("running", json!({})),
        ("finishing", json!({})),
        (
            "done",
            json!({ "result": { "outcome": "succeeded", "cause": null, "seconds": 9, "cleanup": {
                "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" } } }),
        ),
    ] {
        let (status, body) = work.report(&token, &report(&install, state, &extra)).await;
        assert_eq!(status, StatusCode::OK, "{state}: {body}");
    }

    let (status, item) = work.claim(&token, &hearing()).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["type"], "model_pull");
    assert_eq!(item["parameters"]["format"], "onnx_transducer");
    for (state, extra) in [
        ("preparing", json!({})),
        ("running", json!({})),
        ("finishing", json!({})),
        ("done", done(&copy, "downloaded")),
    ] {
        let (status, body) = work.report(&token, &report(&item, state, &extra)).await;
        assert_eq!(status, StatusCode::OK, "{state}: {body}");
    }
    assert_eq!(copies(&work).await[0]["state"], "DOWNLOADED");

    let refused = work.daemons.operate(VALIDATE, json!({ "id": copy })).await;
    assert!(
        refused.to_string().contains("checks a speech model itself"),
        "{refused}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn voc_022_a_claim_for_containers_says_nothing_of_the_formats(pool: sqlx::PgPool) {
    let (work, token) = ready(&pool, &hearing()).await;
    let mut hosting = hearing();
    hosting.as_object_mut().unwrap().remove("modelFormats");
    hosting["applications"] = json!("on");
    hosting["types"] = json!(["container_action"]);
    hosting["kinds"] = json!(["host"]);
    let (status, text) = work.claim(&token, &hosting).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{text}");

    let asked = pull(&work, MODEL).await;
    assert!(asked["data"]["pullModel"]["id"].is_string(), "{asked}");
}
