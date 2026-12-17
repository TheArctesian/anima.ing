//! Synthetic qualification only. No caller's prompt, answers or credentials in history.
use super::{Router, Value, json};
use crate::model::load::runners::Trial;
use std::time::{Duration, Instant};
use uuid::Uuid;

fn tool_answer(message: &Value) -> bool {
    let Some([call]) = message["tool_calls"].as_array().map(Vec::as_slice) else {
        return false;
    };
    call["type"] == "function"
        && call["id"].as_str().is_some_and(|s| !s.is_empty())
        && call["function"]["name"] == "record_number"
        && call["function"]["arguments"]
            .as_str()
            .and_then(|a| serde_json::from_str::<Value>(a).ok())
            == Some(json!({"value":7}))
}

impl Router {
    async fn answer(&self, model: Uuid, prompt: &str, expected: Option<&str>) -> Option<bool> {
        let mut body = json!({"model":model,"messages":[{"role":"user","content":prompt}],
            "temperature":0,"max_tokens":128,"stream":false,"chat_template_kwargs":{"enable_thinking":false}});
        if expected.is_none() {
            body["tool_choice"] = json!("required");
            body["tools"] = json!([{"type":"function","function":{"name":"record_number","parameters":{
                "type":"object","properties":{"value":{"type":"integer"}},"required":["value"]}}}]);
        }
        let mut response = self
            .client
            .post(self.address("/v1/chat/completions"))
            .bearer_auth(self.key.as_str())
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .timeout(Duration::from_secs(420))
            .body(body.to_string())
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?;
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.ok()? {
            if chunk.len() + bytes.len() > 65536 {
                return None;
            }
            bytes.extend_from_slice(&chunk);
        }
        let answer: Value = serde_json::from_slice(&bytes).ok()?;
        let [choice] = answer["choices"].as_array()?.as_slice() else {
            return None;
        };
        let message = &choice["message"];
        Some(match expected {
            Some(text) => {
                choice["finish_reason"] == "stop" && message["content"].as_str()?.trim() == text
            }
            None => choice["finish_reason"] == "tool_calls" && tool_answer(message),
        })
    }

    async fn check_answer(&self, model: Uuid, prompt: &str, expected: Option<&str>) -> Option<()> {
        self.answer(model, prompt, expected).await?.then_some(())
    }

    // Exercise overlapping calls and the same exact reference cases as
    // quality/src/bench/runners/validation. A wrong answer is a durable veto.
    pub(in crate::model::load) async fn references(&self, copy: Uuid) -> Option<bool> {
        let (a,b)=tokio::join!(
            self.answer(copy,"Start with 104 coins. Spend 37, then 18. How many are left? Return only digits.",Some("49")),
            self.answer(copy,"A train leaves at 19:45. It runs for 2 hours 38 minutes. Reply only with arrival time in 24-hour HH:MM.",Some("22:23"))
        );
        if !a? || !b? {
            return Some(false);
        }
        for (question,expected) in [
            ("Convert BETA-31 to lowercase, preserving punctuation. Return only the result.".to_owned(),"beta-31"),
            ("Sort 17, 5, 2, 11 numerically, smallest first. Output only a comma-separated list without spaces.".to_owned(),"2,5,11,17"),
            (ledger("Note ZX9 | code LARCH | shipped 87 units of tin.","Which code appears in note ZX9? Return only the uppercase code."),"LARCH"),
            (ledger("Note AZ6 | received 164 bolts, reserved 25, discarded 7 others.","How many unreserved, undiscarded bolts from AZ6 remain? Reply only with digits."),"132"),
            (ledger("For order YY7: PINE costs 12 and takes 3 days. OAK costs 15 and takes 2 days. ASH costs 17 and takes 1 day.","For YY7 the budget is 16. Choose the fastest route within budget. Return only its uppercase name."),"OAK"),
        ]{
            if !self.answer(copy,&question,Some(expected)).await? {return Some(false);}
        }
        Some(true)
    }

    pub(in crate::model::load) async fn smoke(&self, copy: Uuid) -> Option<()> {
        self.check_answer(
            copy,
            "What is 13 - 4? Answer with the number only.",
            Some("9"),
        )
        .await
    }

    pub(in crate::model::load) async fn quality(&self, copy: Uuid) -> Option<()> {
        self.check_answer(
            copy,
            "Call record_number exactly once with the integer 7. Do not reply in words.",
            None,
        )
        .await?;
        let prompt = format!(
            "The first label is copper. {} Which label came first? Reply with the lowercase word only.",
            "The remaining labels are silver and blue. ".repeat(72)
        );
        self.check_answer(copy, &prompt, Some("copper")).await
    }

    pub(in crate::model::load) async fn benchmark(
        &self,
        copy: Uuid,
        started: Instant,
    ) -> Option<Trial> {
        let startup = started.elapsed();
        let mut samples = Vec::new();
        let model = copy.to_string();
        for i in 0..8 {
            let task = match i % 3 {
                0 => "Describe a greenhouse built on a moon of Jupiter.",
                1 => "Explain why mountain weather changes during a day.",
                _ => "Write a program to sort a list of names by length.",
            };
            let prompt = format!(
                "{i}. {} {task} Write at least 700 words.",
                "The observation deck has a glass roof and a shaded garden. "
                    .repeat(if i % 2 == 0 { 0 } else { 72 })
            );
            samples.push(self.sample(&model, &prompt, 128).await?);
        }
        Trial::new(startup, samples)
    }
}

#[test]
fn require_exact_tool_and_arguments() {
    let mut m = json!({"tool_calls":[{"id":"one","type":"function","function":{"name":"record_number","arguments":"{\"value\":7}"}}]});
    assert!(tool_answer(&m));
    m["tool_calls"][0]["function"]["arguments"] = json!("{\"value\":8}");
    assert!(!tool_answer(&m));
    assert!(!tool_answer(&Value::Null));
}

impl Router {
    pub(in crate::model::load) async fn require_auth(&self) -> Option<()> {
        let url = self.address("/v1/models");
        self.get("/v1/models").await?;
        let status = self.client.get(url).send().await.ok()?.status().as_u16();
        matches!(status, 401 | 403).then_some(())
    }

    pub(in crate::model::load) async fn draft_test(&self, copy: Uuid) -> Option<()> {
        self.check_answer(
            copy,
            "Repeat exactly the following text without quotes: 1 2 3 4 5 6 7 8",
            Some("1 2 3 4 5 6 7 8"),
        )
        .await
    }
}

fn ledger(note: &str, question: &str) -> String {
    let mut lines: Vec<String> = (0..60)
        .map(|i| {
            format!(
                "Note {} | zone {} | shipped {} units of gravel.",
                100 + i,
                i % 8,
                i + 2
            )
        })
        .collect();
    lines.insert(31, note.to_owned());
    lines.push(question.to_owned());
    lines.join("\n")
}

#[test]
fn references_place_the_order_among_distractors() {
    let prompt = ledger("order", "lookup");
    assert_eq!(prompt.lines().count(), 62);
    assert_eq!(prompt.lines().nth(31), Some("order"));
    assert_eq!(prompt.lines().last(), Some("lookup"));
}
