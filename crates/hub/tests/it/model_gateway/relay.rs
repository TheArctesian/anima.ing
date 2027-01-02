//! The routes that carry a request for a cloud model (MGW-001 to MGW-007, MGW-012, MGW-021).

use std::time::Duration;

use anima_hub::fleet::{
    cloud_servers::providers::Unreachable,
    model_gateway::{provider::Opened, upstream::Upstream},
};
use axum::{
    body::{Body, Bytes},
    http::Request,
};
use futures_util::{StreamExt as _, stream};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::mpsc;

use super::yard::{KEY, Yard, compatible, opened};
use crate::daemon::harness::PERMITTED;

const CHAT: &str = "/gateway/v1/chat/completions";
const MESSAGES: &str = "/gateway/v1/messages";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_003_only_the_model_and_the_key_change_on_the_way_to_the_provider(pool: PgPool) {
    let yard = Yard::new(&pool, compatible()).await;
    let answer = r#"{"choices":[],"usage":{"prompt_tokens":7,"completion_tokens":3,"prompt_tokens_details":{"cached_tokens":4}}}"#;
    yard.answers(opened(200, "application/json; charset=utf-8", answer));
    let body = r#"{"model":"deep/org/Big","messages":[{"role":"user","content":"a secret word"}]}"#;
    assert_eq!(yard.asked(CHAT, body).await, (200, answer.to_owned()));
    {
        let got = yard.script.got.lock().unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].url, "https://api.example.com/v1/chat/completions");
        assert_eq!(got[0].body["model"], "org/Big");
        assert_eq!(got[0].body["messages"][0]["content"], "a secret word");
        let mut headers = got[0].headers.clone();
        headers.sort();
        let wanted = [
            ("accept-encoding".to_owned(), "identity".to_owned()),
            ("authorization".to_owned(), format!("Bearer {KEY}")),
            ("content-type".to_owned(), "application/json".to_owned()),
        ];
        assert_eq!(headers, wanted);
    }
    let record = yard.record().await;
    for (field, wanted) in [
        ("upstream", json!("deep")),
        ("model", json!("org/Big")),
        ("endpoint", json!("chat_completions")),
        ("input_tokens", json!(7)),
        ("output_tokens", json!(3)),
        ("cache_read_tokens", json!(4)),
        ("cache_write_tokens", json!(null)),
        ("outcome", json!("done")),
    ] {
        assert_eq!(record[field], wanted, "{field}");
    }
    assert!(!record.to_string().contains("secret word"));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_006_each_part_passes_at_once_and_the_caller_can_stop_the_provider(pool: PgPool) {
    let yard = Yard::new(&pool, compatible()).await;
    let (sender, parts) = mpsc::channel::<Result<Bytes, Unreachable>>(1);
    let parts = stream::unfold(parts, |mut parts| async {
        parts.recv().await.map(|part| (part, parts))
    });
    yard.answers(Opened {
        parts: parts.boxed(),
        ..opened(200, "text/event-stream", "")
    });
    let body = r#"{"model":"deep/org/Big","stream":true}"#;
    let response = yard.ask(CHAT, &yard.credential, body).await;
    let mut events = response.into_body().into_data_stream();
    for part in ["data: {\"n\":1}\n\n", "data: {\"n\":2}\n\n"] {
        sender.send(Ok(Bytes::from(part))).await.unwrap();
        // The next part is not sent yet, so a held part would never come.
        let came = tokio::time::timeout(Duration::from_secs(5), events.next());
        assert_eq!(came.await.unwrap().unwrap().unwrap(), part);
    }
    assert!(!sender.is_closed());
    drop(events);
    let stopped = tokio::time::timeout(Duration::from_secs(5), sender.closed());
    stopped
        .await
        .expect("the request at the provider must stop");
    assert_eq!(yard.record().await["outcome"], "cancelled");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_002_only_the_credential_of_a_computer_opens_the_routes(pool: PgPool) {
    let yard = Yard::new(&pool, compatible()).await;
    let body = r#"{"model":"deep/org/Big"}"#;
    let never_issued = format!("anima-ma-{}", "A".repeat(43));
    for credential in [yard.hub.operator.as_str(), &never_issued, "", KEY] {
        let refused = yard.ask(CHAT, credential, body).await;
        assert_eq!(refused.status().as_u16(), 401);
    }
    let list = |credential: &str| {
        Request::get("/gateway/v1/models")
            .header("authorization", format!("Bearer {credential}"))
            .body(Body::empty())
            .unwrap()
    };
    // The hub serves the same routes as the rest of this test asks.
    let (status, _) = yard.hub.send(list(&yard.hub.operator), PERMITTED).await;
    assert_eq!(status.as_u16(), 401);
    let (status, models) = yard.hub.send(list(&yard.credential), PERMITTED).await;
    assert_eq!(status.as_u16(), 200);
    let mut models: Value = serde_json::from_str(&models).unwrap();
    assert!(models["data"][0]["created"].take().is_i64());
    let wanted = json!([{ "id": "deep/org/Big", "object": "model", "created": null, "owned_by": "deep",
        "forms": ["chat_completions", "responses", "messages"] }]);
    assert_eq!(models["data"], wanted);
    assert!(yard.script.got.lock().unwrap().is_empty());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_022_a_model_that_the_person_does_not_offer_reaches_no_provider(pool: PgPool) {
    let yard = Yard::new(&pool, compatible()).await;
    for model in ["deep/other", "else/org/Big", "org/Big", "deep/"] {
        let (status, text) = yard
            .asked(CHAT, &json!({ "model": model }).to_string())
            .await;
        assert_eq!(status, 404, "{model}: {text}");
        assert!(text.contains("model_unknown") && !text.contains(model));
    }
    assert!(yard.script.got.lock().unwrap().is_empty());
    let record = yard.record().await;
    assert_eq!(record["model"], "unknown");
    assert_eq!(record["outcome"], "model_unknown");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_005_the_key_never_reaches_the_program(pool: PgPool) {
    let yard = Yard::new(&pool, compatible()).await;
    let quoted = json!({ "error": { "message": format!("Wrong key: {KEY}") } }).to_string();
    let body = r#"{"model":"deep/org/Big"}"#;
    for (status, media, code) in [
        (401, "application/json", "provider_key"),
        (400, "application/json", "provider_failed"),
        (403, "text/html", "provider_failed"),
        (302, "application/json", "provider_failed"),
    ] {
        yard.answers(opened(status, media, &quoted));
        let (answered, text) = yard.asked(CHAT, body).await;
        assert_eq!(answered, 502, "{status}");
        assert!(text.contains(code) && !text.contains(KEY), "{text}");
    }
    let plain = r#"{"error":{"message":"The context is too long."}}"#;
    yard.answers(opened(400, "application/json", plain));
    assert_eq!(yard.asked(CHAT, body).await, (400, plain.to_owned()));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_005_a_good_answer_that_quotes_the_key_breaks_off_before_it(pool: PgPool) {
    let yard = Yard::new(&pool, compatible()).await;
    let (start, end) = KEY.split_at(9);
    let parts = [format!("data: {start}"), format!("{end}\n\n")];
    let parts = parts.map(|part| Ok::<_, Unreachable>(Bytes::from(part)));
    yard.answers(Opened {
        parts: stream::iter(parts).boxed(),
        ..opened(200, "text/event-stream", "")
    });
    let body = r#"{"model":"deep/org/Big","stream":true}"#;
    let response = yard.ask(CHAT, &yard.credential, body).await;
    let mut events = response.into_body().into_data_stream();
    assert_eq!(events.next().await.unwrap().unwrap(), "data: ");
    assert!(events.next().await.unwrap().is_err());
    assert_eq!(yard.record().await["outcome"], "failed");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_012_an_upload_that_breaks_off_is_recorded_as_cancelled(pool: PgPool) {
    let yard = Yard::new(&pool, compatible()).await;
    let parts = [Ok(Bytes::from("{")), Err(std::io::Error::other("gone"))];
    let body = Body::from_stream(stream::iter(parts));
    let response = yard.ask(CHAT, &yard.credential, body).await;
    assert_eq!(response.status().as_u16(), 400);
    assert_eq!(yard.record().await["outcome"], "cancelled");
    assert!(yard.script.got.lock().unwrap().is_empty());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_021_a_form_that_the_provider_does_not_take_is_refused(pool: PgPool) {
    let yard = Yard::new(&pool, Upstream::Anthropic).await;
    let body = r#"{"model":"deep/org/Big"}"#;
    let (status, text) = yard.asked(CHAT, body).await;
    assert_eq!(status, 400);
    assert!(text.contains("endpoint_unsupported"), "{text}");
    yard.answers(opened(200, "application/json", "{}"));
    assert_eq!(yard.asked(MESSAGES, body).await.0, 200);
    let got = yard.script.got.lock().unwrap();
    assert_eq!(got.len(), 1);
    let header = |name: &str| (got[0].headers.iter()).find(|(given, _)| given == name);
    assert_eq!(header("x-api-key").unwrap().1, KEY);
    assert_eq!(header("anthropic-version").unwrap().1, "2023-06-01");
    assert!(header("authorization").is_none());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn mgw_019_bedrock_is_asked_at_its_second_path_when_the_first_has_no_such_model(
    pool: PgPool,
) {
    let yard = Yard::new(&pool, Upstream::bedrock("us-east-1").unwrap()).await;
    yard.answers(opened(404, "application/json", "{}"));
    yard.answers(opened(200, "application/json", "{}"));
    let (status, _) = yard.asked(CHAT, r#"{"model":"deep/org/Big"}"#).await;
    assert_eq!(status, 200);
    let got = yard.script.got.lock().unwrap();
    let urls: Vec<_> = got.iter().map(|got| got.url.as_str()).collect();
    let host = "https://bedrock-mantle.us-east-1.api.aws";
    let wanted = ["v1", "openai/v1"].map(|path| format!("{host}/{path}/chat/completions"));
    assert_eq!(urls, wanted);
}
