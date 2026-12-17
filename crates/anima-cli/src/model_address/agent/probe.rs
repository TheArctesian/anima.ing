use serde_json::{Value, json};
pub(super) fn request() -> Value {
    json!({"temperature":0,"input":"Call record_number exactly once with the integer 7. Do not reply in words.","stream":false,"tools":[{"type":"function","name":"record_number","description":"Record an integer","parameters":{"type":"object","properties":{"value":{"type":"integer"}},"required":["value"]}}]})
}
pub(super) fn valid(reply: &Value) -> bool {
    let Some([call]) = reply["output"].as_array().map(Vec::as_slice) else {
        return false;
    };
    reply["status"] == "completed"
        && call["type"] == "function_call"
        && call["name"] == "record_number"
        && call["call_id"].as_str().is_some_and(|v| !v.is_empty())
        && call["arguments"]
            .as_str()
            .and_then(|v| serde_json::from_str::<Value>(v).ok())
            == Some(json!({"value":7}))
}

#[tokio::test]
#[ignore = "needs a running Ollama server with gemma4:26b installed"]
async fn local_agent_real_ollama() {
    let model = "@ollama/gemma4:26b";
    let list = super::direct::inventory().await;
    assert!(list.iter().any(|v| v["id"] == model));
    let origin = crate::hub::Origin::parse("http://127.0.0.1:1").unwrap();
    for responses in [true, false] {
        super::check(origin.clone(), model.into(), responses)
            .await
            .unwrap();
    }
    use super::chat::{ChatMessage, ChatRole};
    let mut text = String::new();
    super::chat::send(
        origin,
        model.into(),
        vec![ChatMessage {
            role: ChatRole::User,
            content: "Reply only with hello.".into(),
        }],
        |chunk| {
            text.push_str(&chunk);
            true
        },
    )
    .await
    .unwrap();
    assert!(!text.is_empty());
}
