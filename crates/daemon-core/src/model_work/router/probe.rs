//! The fixed request of `model_measure` and its answer check (K11 Sections 2 and 4, PULL-011). The hub sends no
//! prompt: the probe is a word, and the request and the check are fixed here. Pure: the probe process does the I/O.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::model_work::cause::Cause;
use crate::model_work::names::Probe;

/// The probe process reads at most this much of an answer.
pub const MAX_ANSWER_BYTES: u64 = 256 << 10;

/// The causes that the probe process gives back; each other end is `probe_failed`.
pub const PROBE_CAUSES: [Cause; 1] = [Cause::ProbeFailed];

const PROMPT: &str = "What is 2 + 3? Answer with the number only.";
const EXPECTED: u64 = 5;

/// The order of the probe process, on its standard input. `key` is the server key (Section 9).
#[derive(Clone, Serialize, Deserialize)]
pub struct ProbeOrder {
    pub port: u16,
    pub key: String,
    pub copy: Uuid,
    /// The word of the probe (`Probe`).
    pub probe: String,
    /// The process of the daemon: the probe process ends when it is gone.
    pub parent: u32,
}

/// The body of `POST /v1/chat/completions` for `text_short`, or `None` for a probe that this version does not send.
#[must_use]
pub fn request(probe: Probe, copy: Uuid) -> Option<Value> {
    match probe {
        Probe::TextShort => Some(json!({
            "model": copy,
            "messages": [{ "role": "user", "content": PROMPT }],
            "temperature": 0,
            "max_tokens": 256,
            "stream": false,
            "chat_template_kwargs": { "enable_thinking": false },
        })),
        // TODO(L1-8 follow-up): the fixed image of `vision_short` (K11 Section 2).
        Probe::VisionShort => None,
    }
}

/// The answer is correct when the text of the first choice, after a reasoning block, ends with the number 5 as
/// its last number.
#[must_use]
pub fn answer_correct(answer: &[u8]) -> bool {
    let Ok(value) = serde_json::from_slice::<Value>(answer) else {
        return false;
    };
    let Some(text) = value["choices"][0]["message"]["content"].as_str() else {
        return false;
    };
    let text = text.rsplit("</think>").next().unwrap_or(text);
    last_number(text) == Some(EXPECTED)
}

fn last_number(text: &str) -> Option<u64> {
    text.split(|c: char| !c.is_ascii_digit())
        .rfind(|part| !part.is_empty())
        .and_then(|part| part.parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(text: &str) -> Vec<u8> {
        json!({ "choices": [{ "message": { "role": "assistant", "content": text } }] })
            .to_string()
            .into_bytes()
    }

    #[test]
    fn pull_011_only_the_fixed_answer_validates_a_copy() {
        for good in [
            "5",
            " 5\n",
            "The answer is 5.",
            "2 + 3 = 5",
            "<think>2 and 3 make 6?</think>5",
        ] {
            assert!(answer_correct(&answer(good)), "{good}");
        }
        for bad in ["", "five", "6", "5 or 6", "<think>5</think>six"] {
            assert!(!answer_correct(&answer(bad)), "{bad}");
        }
        assert!(!answer_correct(b"not json"));
        assert!(!answer_correct(br#"{"choices":[]}"#));
    }

    #[test]
    fn the_hub_sends_no_prompt_and_vision_waits() {
        let copy = Uuid::nil();
        let body = request(Probe::TextShort, copy).expect("text_short");
        assert_eq!(body["messages"][0]["content"], PROMPT);
        assert_eq!(body["model"], json!(copy));
        assert!(request(Probe::VisionShort, copy).is_none());
    }
}
