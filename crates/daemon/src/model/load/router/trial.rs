//! The same fixed chat requests on both local engines and on a split.
//! Only generated content starts the first-token clock, never an SSE role event.
use super::Router;
use daemon_core::model_work::router::probe::MAX_ANSWER_BYTES;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const PROMPTS: [&str; 3] = [
    "Count upwards from one to fifty.",
    "Write a paragraph about rain in a forest.",
    "List the integers from 100 to 200.",
];

pub(in crate::model::load) struct Timing {
    pub elapsed: Duration,
    pub first: Duration,
    pub decode: Option<f64>,
}

#[derive(Default)]
struct Stream {
    first: Option<Duration>,
    tokens: Option<u64>,
    done: bool,
}

impl Stream {
    fn line(&mut self, line: &[u8], elapsed: Duration) -> Option<()> {
        let Some(body) = std::str::from_utf8(line).ok()?.trim().strip_prefix("data:") else {
            return Some(());
        };
        if body.trim() == "[DONE]" {
            self.done = true;
            return Some(());
        }
        let packet: Value = serde_json::from_str(body).ok()?;
        if self.done || packet.get("error").is_some() {
            return None;
        }
        let delta = &packet["choices"][0]["delta"];
        if ["content", "reasoning_content", "reasoning"]
            .iter()
            .any(|&k| delta[k].as_str().is_some_and(|s| !s.is_empty()))
        {
            self.first.get_or_insert(elapsed);
        }
        if let Some(n) = packet["usage"]["completion_tokens"].as_u64() {
            self.tokens = Some(n);
        }
        Some(())
    }

    fn finish(self) -> Option<Duration> {
        (self.done && self.tokens == Some(u64::from(Router::TRIAL_TOKENS)))
            .then_some(self.first)
            .flatten()
    }
}

impl Router {
    pub(in crate::model::load) const TRIAL_TOKENS: u32 = 16;

    pub(in crate::model::load) async fn validate_split(&self, copy: uuid::Uuid) -> bool {
        use daemon_core::model_work::{names::Probe, router::probe};
        let Some(body) = probe::request(Probe::TextShort, copy) else {
            return false;
        };
        let Ok(mut response) = self
            .client
            .post(self.address("/v1/chat/completions"))
            .bearer_auth(self.key.as_str())
            .timeout(Duration::from_secs(30))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_string())
            .send()
            .await
        else {
            return false;
        };
        if response.status() != reqwest::StatusCode::OK {
            return false;
        }
        let mut bytes = Vec::new();
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) if (bytes.len() + chunk.len()) as u64 <= MAX_ANSWER_BYTES => {
                    bytes.extend_from_slice(&chunk);
                }
                Ok(None) => return probe::answer_correct(&bytes),
                _ => return false,
            }
        }
    }

    async fn sample(&self, model: &str, prompt: &str) -> Option<(Duration, Duration)> {
        let body = json!({"model":model,"messages":[{"role":"user","content":prompt}],
            "temperature":0,"max_tokens":Self::TRIAL_TOKENS,"ignore_eos":true,"cache_prompt":false,
            "stream":true,"stream_options":{"include_usage":true}});
        let start = Instant::now();
        let mut response = self
            .client
            .post(self.address("/v1/chat/completions"))
            .bearer_auth(self.key.as_str())
            .timeout(Duration::from_secs(30))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_string())
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?;
        let mut pending = Vec::new();
        let mut count = 0_u64;
        let mut stream = Stream::default();
        while let Some(chunk) = response.chunk().await.ok()? {
            count = count.checked_add(chunk.len() as u64)?;
            if count > MAX_ANSWER_BYTES {
                return None;
            }
            pending.extend_from_slice(&chunk);
            if let Some(end) = pending.iter().rposition(|&b| b == b'\n') {
                for line in pending[..end].split(|&b| b == b'\n') {
                    stream.line(line, start.elapsed())?;
                }
                pending.drain(..=end);
            }
        }
        stream.line(&pending, start.elapsed())?;
        Some((start.elapsed(), stream.finish()?))
    }

    pub(in crate::model::load) async fn calibrate(&self, model: &str) -> Option<Timing> {
        let mut elapsed = Duration::ZERO;
        let mut first = Duration::ZERO;
        let mut decode = Duration::ZERO;
        for prompt in PROMPTS {
            let (time, token) = self.sample(model, prompt).await?;
            elapsed += time;
            first = first.max(token);
            decode += time.saturating_sub(token);
        }
        Some(Timing {
            elapsed: elapsed / 3,
            first,
            decode: (!decode.is_zero())
                .then(|| f64::from(3 * (Self::TRIAL_TOKENS - 1)) / decode.as_secs_f64()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn v1_replay_a_split_must_pass_the_fixed_probe_before_publication() {
        use axum::{Json, Router as App, routing::post};
        use uuid::Uuid;
        let copy = Uuid::from_u128(5);
        let app = App::new().route(
            "/v1/chat/completions",
            post(move |Json(body): Json<Value>| async move {
                let answer = if body["model"] == copy.to_string() {
                    "5"
                } else {
                    "6"
                };
                Json(json!({"choices":[{"message":{"content":answer}}]}))
            }),
        );
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let router = Router::new(
            socket.local_addr().unwrap().port(),
            zeroize::Zeroizing::new("fixture".to_owned()),
        )
        .unwrap();
        let server = tokio::spawn(async move {
            axum::serve(socket, app).await.unwrap();
        });
        assert!(!router.validate_split(Uuid::nil()).await);
        assert!(router.validate_split(copy).await);
        server.abort();
    }

    #[test]
    fn v1_replay_timing_requires_a_complete_stream_and_excludes_a_role_marker() {
        let mut s = Stream::default();
        let time = Duration::from_millis(80);
        s.line(
            br#"data: {"choices":[{"delta":{"role":"assistant"}}]}"#,
            Duration::ZERO,
        )
        .unwrap();
        assert!(s.first.is_none());
        s.line(
            br#"data: {"choices":[{"delta":{"reasoning_content":"A"}}]}"#,
            time,
        )
        .unwrap();
        s.line(
            br#"data: {"usage":{"completion_tokens":16},"choices":[]}"#,
            time * 2,
        )
        .unwrap();
        s.line(b"data: [DONE]", time * 2).unwrap();
        assert_eq!(s.finish(), Some(time));
        assert!(
            Stream {
                done: true,
                first: Some(time),
                tokens: Some(15)
            }
            .finish()
            .is_none()
        );
    }
}
