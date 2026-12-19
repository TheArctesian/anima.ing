//! The model's training window can exceed the runtime's active allocation.
use serde_json::{Value, json};

pub(super) fn tokens(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok().filter(|n| *n > 0)
}

pub(super) fn effective(active: Option<u32>, maximum: Option<u32>) -> Option<u32> {
    active.into_iter().chain(maximum).min()
}

pub(super) fn ollama_max(info: &Value) -> Option<u32> {
    let metadata = info["model_info"].as_object()?;
    if let Some(architecture) = metadata.get("general.architecture").and_then(Value::as_str) {
        return tokens(metadata.get(&format!("{architecture}.context_length"))?);
    }
    metadata
        .iter()
        .filter(|(key, _)| key.ends_with(".context_length"))
        .filter_map(|(_, value)| tokens(value))
        .min()
}

// OpenAI-compatible endpoints do not resize a loaded model. Reserve at
// least half the window for input, without discarding conversation turns.
pub(super) fn budget(path: &str, body: &mut Value, context: Option<u32>) {
    let Some(window) = context else { return };
    let key = if path == "/v1/responses" {
        "max_output_tokens"
    } else {
        "max_tokens"
    };
    let ceiling = (window / 2).max(1);
    if body[key].is_null()
        || body[key]
            .as_u64()
            .is_some_and(|limit| limit > u64::from(ceiling))
    {
        body[key] = json!(ceiling);
    }
}

#[test]
fn local_agent_active_context_is_bounded_by_model_metadata() {
    let info = json!({"model_info":{"general.architecture":"llama","clip.context_length":128,"llama.context_length":32768}});
    assert_eq!(ollama_max(&info), Some(32768));
    assert_eq!(effective(Some(4096), ollama_max(&info)), Some(4096));
    assert_eq!(effective(Some(65536), ollama_max(&info)), Some(32768));
    for value in [json!(-1), json!(0), json!(u64::MAX), json!("1234")] {
        assert_eq!(tokens(&value), None);
    }
    let mut studio = json!({"id":"foo","state":"loaded","type":"llm","loaded_context_length":8192,"max_context_length":32768});
    assert_eq!(super::studio::legacy(&studio).unwrap()["context"], 8192);
    studio["state"] = json!("unloaded");
    assert_eq!(super::studio::legacy(&studio).unwrap()["context"], 32768);
}

#[test]
fn local_agent_context_limits_follow_the_current_request() {
    let original = json!({"messages":[{"role":"user","content":"keep this"}]});
    let mut body = original.clone();
    budget("/v1/chat/completions", &mut body, None);
    assert_eq!(body, original);
    budget("/v1/chat/completions", &mut body, Some(8192));
    assert_eq!(body["messages"], original["messages"]);
    assert_eq!(body["max_tokens"], 4096);
    budget("/v1/messages", &mut body, Some(4096));
    assert_eq!(body["max_tokens"], 2048);
    budget("/v1/messages", &mut body, Some(32768));
    assert_eq!(body["max_tokens"], 2048);
    let mut body = json!({"input":"hello"});
    budget("/v1/responses", &mut body, Some(8192));
    assert_eq!(body, json!({"input":"hello","max_output_tokens":4096}));
}
