//! Bounded model-runtime response transformations for the local model address.

use bytes::{Buf as _, Bytes, BytesMut};
use serde_json::{Value, json};
use thiserror::Error;

/// The last event of the Responses API holds the whole answer.
const MAX_EVENT_LINE: usize = 8 << 20;
pub(super) const MAX_JSON_REPLY: usize = 64 << 20;

#[derive(Debug, Error)]
pub(super) enum RuntimeReplyError {
    #[error("the model runtime sent an invalid JSON object")]
    InvalidJson,
    #[error("the model runtime reply exceeded its size limit")]
    TooLarge,
    #[error("the model runtime ended in the middle of an event line")]
    Truncated,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Usage {
    pub input: Option<u64>,
    pub output: Option<u64>,
    timing: Option<(u64, i32)>,
}

impl Usage {
    // A runtime can put the counters and timings in separate stream events.
    pub fn decode_ms(self) -> Option<i32> {
        let (tokens, ms) = self.timing?;
        (self.output == Some(tokens)).then_some(ms)
    }

    fn update(&mut self, event: &Value) {
        let timing = &event["timings"];
        if let (Some(count), Some(ms)) = (
            timing["predicted_n"].as_u64(),
            timing["predicted_ms"].as_f64(),
        ) && (1.0..=f64::from(i32::MAX)).contains(&ms)
        {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "bounded above, round to whole milliseconds"
            )]
            let elapsed = ms.round() as i32;
            self.timing = Some((count, elapsed));
        }
        let usage = &event["usage"];
        self.input = usage["prompt_tokens"]
            .as_u64()
            .or_else(|| usage["input_tokens"].as_u64())
            .or(self.input);
        self.output = usage["completion_tokens"]
            .as_u64()
            .or_else(|| usage["output_tokens"].as_u64())
            .or(self.output);
    }
}

pub(super) fn rewrite_request(
    body: &mut serde_json::Map<String, Value>,
    copy: uuid::Uuid,
    openai: bool,
) -> bool {
    body.insert("model".to_owned(), json!(copy));
    openai && ask_for_usage(body)
}

/// Asks for the counts at the end of a stream of chat completions. `true` when the caller did not
/// ask for them, so the event with them must not reach it.
pub(super) fn ask_for_usage(body: &mut serde_json::Map<String, Value>) -> bool {
    if body.get("stream").and_then(Value::as_bool) != Some(true) {
        return false;
    }
    let options = body.entry("stream_options").or_insert_with(|| json!({}));
    if !options.is_object() {
        return false;
    }
    let include = options["include_usage"].as_bool() == Some(true);
    options["include_usage"] = Value::Bool(true);
    !include
}

fn restore_model(event: &mut Value, caller_model: &str) -> Result<(), RuntimeReplyError> {
    let object = event
        .as_object_mut()
        .ok_or(RuntimeReplyError::InvalidJson)?;
    if let Some(model) = object.get_mut("response").and_then(|v| v.get_mut("model")) {
        *model = json!(caller_model);
    }
    if let Some(model) = object.get_mut("model") {
        *model = json!(caller_model);
    }
    if let Some(model) = object
        .get_mut("message")
        .and_then(|value| value.get_mut("model"))
    {
        *model = json!(caller_model);
    }
    Ok(())
}

pub(super) fn json_reply(
    bytes: &[u8],
    caller_model: &str,
) -> Result<(Bytes, Usage), RuntimeReplyError> {
    if bytes.len() > MAX_JSON_REPLY {
        return Err(RuntimeReplyError::TooLarge);
    }
    let mut event: Value =
        serde_json::from_slice(bytes).map_err(|_| RuntimeReplyError::InvalidJson)?;
    let mut usage = Usage::default();
    usage.update(&event);
    restore_model(&mut event, caller_model)?;
    let encoded = serde_json::to_vec(&event).map_err(|_| RuntimeReplyError::InvalidJson)?;
    if encoded.len() > MAX_JSON_REPLY {
        return Err(RuntimeReplyError::TooLarge);
    }
    Ok((Bytes::from(encoded), usage))
}

/// Holds one incomplete line. Complete lines are emitted as soon as their delimiter arrives.
pub(super) struct EventLines {
    line: BytesMut,
    caller_model: String,
    hide_usage: bool,
    usage: Usage,
}

impl EventLines {
    pub fn new(caller_model: String, hide_usage: bool) -> Self {
        Self {
            line: BytesMut::new(),
            caller_model,
            hide_usage,
            usage: Usage::default(),
        }
    }

    pub fn next(&mut self, chunk: &mut Bytes) -> Result<Option<Bytes>, RuntimeReplyError> {
        let Some(end) = chunk.iter().position(|byte| *byte == b'\n') else {
            self.extend(chunk)?;
            chunk.advance(chunk.len());
            return Ok(None);
        };
        self.extend(&chunk.split_to(end + 1))?;
        let line = self.line.split().freeze();
        self.rewrite(line)
    }

    fn extend(&mut self, bytes: &[u8]) -> Result<(), RuntimeReplyError> {
        if bytes.len() > MAX_EVENT_LINE.saturating_sub(self.line.len()) {
            return Err(RuntimeReplyError::TooLarge);
        }
        self.line.extend_from_slice(bytes);
        Ok(())
    }

    fn rewrite(&mut self, line: Bytes) -> Result<Option<Bytes>, RuntimeReplyError> {
        let Some(data) = line.strip_prefix(b"data:") else {
            return Ok(Some(line));
        };
        let data = data.trim_ascii();
        if data.is_empty() || data == b"[DONE]" {
            return Ok(Some(line));
        }
        let mut event: Value =
            serde_json::from_slice(data).map_err(|_| RuntimeReplyError::InvalidJson)?;
        self.usage.update(&event);
        if let Some(message) = event.get("message").or_else(|| event.get("response")) {
            self.usage.update(message);
        }
        if self.hide_usage
            && event["choices"].as_array().is_some_and(Vec::is_empty)
            && event["usage"].is_object()
        {
            return Ok(None);
        }
        restore_model(&mut event, &self.caller_model)?;
        let mut encoded = b"data: ".to_vec();
        serde_json::to_writer(&mut encoded, &event).map_err(|_| RuntimeReplyError::InvalidJson)?;
        encoded.push(b'\n');
        if encoded.len() > MAX_EVENT_LINE {
            return Err(RuntimeReplyError::TooLarge);
        }
        Ok(Some(Bytes::from(encoded)))
    }

    pub const fn usage(&self) -> Usage {
        self.usage
    }

    pub fn finish(self) -> Result<Usage, RuntimeReplyError> {
        if self.line.is_empty() {
            Ok(self.usage)
        } else {
            Err(RuntimeReplyError::Truncated)
        }
    }
}

#[cfg(test)]
#[path = "protocol/tests.rs"]
mod tests;
