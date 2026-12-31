use serde_json::{Value, json};
pub(super) fn request() -> Value {
    json!({"temperature":0,"input":"Call record_number exactly once with the integer 7. Do not reply in words.","stream":false,"tools":[{"type":"function","name":"record_number","description":"Record an integer","parameters":{"type":"object","properties":{"value":{"type":"integer"}},"required":["value"]}}]})
}
pub(super) fn valid(reply: &Value) -> bool {
    // Reasoning models may emit a separate trace before the single tool call.
    let Some(output) = reply["output"].as_array() else {
        return false;
    };
    let mut actions = output.iter().filter(|entry| entry["type"] != "reasoning");
    let (Some(call), None) = (actions.next(), actions.next()) else {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "needs a running Ollama server with gemma4:26b installed"]
    async fn local_agent_real_ollama() {
        use crate::model_address::agent::{chat, check, direct};
        use chat::{ChatMessage, ChatRole};
        let model = "@ollama/gemma4:26b";
        let list = direct::inventory().await;
        assert!(list.iter().any(|v| v["id"] == model));
        let origin = crate::hub::Origin::parse("http://127.0.0.1:1").unwrap();
        for responses in [true, false] {
            check(origin.clone(), model.into(), responses)
                .await
                .unwrap();
        }
        let mut text = String::new();
        chat::send(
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
        assert_ne!(text, "");
    }

    #[test]
    fn local_agent_reasoning_does_not_count_as_an_action() {
        let call = json!({"type":"function_call","call_id":"one","name":"record_number","arguments":r#"{"value":7}"#});
        let reasoning = json!({"type":"reasoning","status":"completed","summary":[]});
        let mut reply = json!({"status":"completed","output":[reasoning,call]});
        assert!(valid(&reply));
        reply["output"] = json!([reasoning, call, call]);
        assert!(!valid(&reply));
        reply["output"] = json!([reasoning,{"type":"message"},call]);
        assert!(!valid(&reply));
        reply["output"] = json!([reasoning]);
        assert!(!valid(&reply));
        assert!(!valid(&json!({"output_text":"record_number(7)"})));
        reply["output"] = json!([reasoning, call]);
        reply["output"][1]["arguments"] = json!("{}");
        assert!(!valid(&reply));
    }
}
