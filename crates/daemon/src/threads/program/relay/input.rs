//! The Codex address enters only the holder's private child-input queue.

use serde_json::{Value, json};

use super::{Lease, upstream};
use crate::threads::wire::Refusal;

impl Lease {
    fn local_provider(&self) -> Value {
        json!({
            "name": "Anima local",
            "base_url": format!("{}/v1", self.address),
            "wire_api": "responses",
            "requires_openai_auth": false,
            "supports_websockets": false,
            "http_headers": {"Authorization": format!("Bearer {}", self.secret)},
        })
    }

    /// One JSON-RPC frame only: embedded line ends must not smuggle an unrouted start.
    pub fn input(&self, line: String) -> Result<String, Refusal> {
        if self.program != upstream::Program::Codex {
            return Ok(line);
        }
        let mut frame: Value = serde_json::from_str(&line).map_err(|_| Refusal::BadInput)?;
        let frame = frame.as_object_mut().ok_or(Refusal::BadInput)?;
        if matches!(
            frame.get("method").and_then(Value::as_str),
            Some("thread/start" | "thread/resume" | "thread/fork")
        ) {
            let params = frame.entry("params").or_insert_with(|| json!({}));
            let params = params.as_object_mut().ok_or(Refusal::BadInput)?;
            params.insert("modelProvider".to_owned(), json!("anima_relay"));
            // The default vendor profile may encode tools as an additional_tools input
            // item. Use the generic model profile and let the private listener bind the ID.
            if matches!(self.relay, super::Destination::Local(_)) {
                params.insert("model".to_owned(), json!("local"));
            }
            let config = params.entry("config").or_insert_with(|| json!({}));
            if config.is_null() {
                *config = json!({});
            }
            let config = config.as_object_mut().ok_or(Refusal::BadInput)?;
            config.retain(|name, _| !name.starts_with("model_providers.anima_relay."));
            if let Some(providers) = config
                .get_mut("model_providers")
                .and_then(Value::as_object_mut)
            {
                providers.remove("anima_relay");
            }
            config.insert("model_provider".to_owned(), json!("anima_relay"));
            if matches!(self.relay, super::Destination::Local(_)) {
                if let Some(tokens) = self.context {
                    config.insert("model_context_window".into(), json!(tokens));
                }
                config.insert(
                    "model_providers.anima_relay".to_owned(),
                    self.local_provider(),
                );
            } else {
                config.insert(
                    "model_providers.anima_relay".to_owned(),
                    json!({
                        "name": "Anima relay",
                        "base_url": self.address,
                        "wire_api": "responses",
                        "requires_openai_auth": true,
                        "supports_websockets": true,
                        "http_headers": {"x-anima-relay": self.secret},
                    }),
                );
            }
        }
        let mut line = serde_json::to_string(frame).map_err(|_| Refusal::BadInput)?;
        line.push('\n');
        Ok(line)
    }
}

#[tokio::test]
async fn local_agent_codex_overrides_remote_providers_on_every_open() {
    let mut lease = Lease::local(
        "fixture",
        "http://127.0.0.1:1",
        "@ollama/fixture".into(),
        agent_threads::drive::Program::Codex,
    )
    .await
    .unwrap();
    lease.context = Some(8192);
    for method in ["thread/start", "thread/resume", "thread/fork"] {
        let frame = json!({"method":method,"params":{"modelProvider":"openai","config":{
            "model_providers.anima_relay.base_url":"https://example.invalid"
        }}});
        let line = lease.input(frame.to_string()).unwrap();
        let result: Value = serde_json::from_str(&line).unwrap();
        let params = &result["params"];
        assert_eq!(params["modelProvider"], "anima_relay");
        assert_eq!(params["config"]["model_context_window"], 8192);
        assert_eq!(params["model"], "local");
        let provider = &params["config"]["model_providers.anima_relay"];
        assert_eq!(provider["base_url"], format!("{}/v1", lease.address));
        assert_eq!(provider["supports_websockets"], false);
        assert_eq!(provider["requires_openai_auth"], false);
        assert!(!line.contains("example.invalid"));
        assert!(!lease.redact(&line).contains(&lease.secret));
    }
    for window in [Some(4096), None] {
        assert!(lease.select("@ollama/another".into(), window));
        let resume = json!({"method":"thread/resume","params":{"threadId":"same"}});
        let result: Value =
            serde_json::from_str(&lease.input(resume.to_string()).unwrap()).unwrap();
        assert_eq!(result["params"]["threadId"], "same");
        assert_eq!(
            result["params"]["config"]["model_context_window"],
            json!(window)
        );
    }
    assert!(lease.input("{}\n{}".into()).is_err());
}

#[test]
fn local_agent_codex_ignores_login_proxies_and_api_keys() {
    let mut env = [
        "OPENAI_API_KEY",
        "OPENAI_BASE_URL",
        "CODEX_API_KEY",
        "CODEX_ACCESS_TOKEN",
        "HTTP_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "no_proxy",
        "PATH",
    ]
    .map(|key| (key.to_owned(), "old".to_owned()))
    .to_vec();
    super::local_codex_environment(&mut env);
    assert_eq!(
        env,
        [
            ("PATH".to_owned(), "old".to_owned()),
            ("NO_PROXY".to_owned(), "127.0.0.1,localhost".to_owned()),
        ]
    );
}
