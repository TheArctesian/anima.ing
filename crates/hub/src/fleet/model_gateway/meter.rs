//! Reads the token counts out of an answer that passes, and keeps no other part of it
//! (MGW-012, LOG-007). Pure. An answer that it cannot read has unknown counts, never a fault.

use serde::Deserialize;

/// The most of one event, or of an answer that is not a stream, that it looks at.
const MOST: usize = 4 * 1024 * 1024;

/// The last event of a stream in the forms Messages and Responses.
const LAST: [&str; 3] = ["message_stop", "response.completed", "response.incomplete"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Tokens {
    pub input: Option<i64>,
    pub output: Option<i64>,
    /// The parts of `input` that the provider read from its cache and wrote to it. Each has its
    /// own price, and `None` is not zero.
    pub cache_read: Option<i64>,
    pub cache_written: Option<i64>,
}

#[derive(Default, Deserialize)]
struct Counts {
    #[serde(rename = "input_tokens")]
    input: Option<i64>,
    #[serde(rename = "output_tokens")]
    output: Option<i64>,
    /// The two names of chat completions. A provider can send them beside the other two.
    #[serde(rename = "prompt_tokens")]
    prompt: Option<i64>,
    #[serde(rename = "completion_tokens")]
    completion: Option<i64>,
    #[serde(rename = "cache_creation_input_tokens")]
    cache_written: Option<i64>,
    #[serde(rename = "cache_read_input_tokens")]
    cache_read: Option<i64>,
    /// The cached part in the forms chat completions and Responses.
    #[serde(rename = "prompt_tokens_details")]
    prompt_details: Option<Details>,
    #[serde(rename = "input_tokens_details")]
    input_details: Option<Details>,
}

#[derive(Default, Deserialize)]
struct Details {
    #[serde(rename = "cached_tokens")]
    read: Option<i64>,
    #[serde(rename = "cache_write_tokens")]
    written: Option<i64>,
}

#[derive(Deserialize)]
struct Part {
    #[serde(rename = "type")]
    kind: Option<String>,
    usage: Option<Counts>,
    /// The start of an answer in the form Messages.
    message: Option<Inner>,
    /// The end of an answer in the form Responses.
    response: Option<Inner>,
}

#[derive(Deserialize)]
struct Inner {
    usage: Option<Counts>,
}

pub(super) struct Meter {
    stream: bool,
    held: Vec<u8>,
    /// The held part became too long, so the rest of it is passed over.
    skips: bool,
    tokens: Tokens,
    complete: bool,
}

impl Meter {
    pub const fn new(stream: bool) -> Self {
        Self {
            stream,
            held: Vec::new(),
            skips: false,
            tokens: Tokens {
                input: None,
                output: None,
                cache_read: None,
                cache_written: None,
            },
            complete: false,
        }
    }

    /// Whether the last event of a stream came, or a whole answer in one piece.
    pub const fn complete(&self) -> bool {
        self.complete
    }

    pub fn pass(&mut self, chunk: &[u8]) {
        if !self.stream {
            self.hold(chunk);
            return;
        }
        for piece in chunk.split_inclusive(|&byte| byte == b'\n') {
            self.hold(piece);
            if piece.ends_with(b"\n") {
                self.take();
            }
        }
    }

    /// The counts after the last part.
    pub fn end(&mut self) -> Tokens {
        self.take();
        self.tokens
    }

    fn hold(&mut self, piece: &[u8]) {
        if self.skips || piece.len() > MOST - self.held.len() {
            self.skips = true;
            self.held.clear();
        } else {
            self.held.extend_from_slice(piece);
        }
    }

    fn take(&mut self) {
        let whole = !std::mem::take(&mut self.skips);
        let json = if self.stream {
            self.held.strip_prefix(b"data:").unwrap_or_default()
        } else {
            &self.held
        };
        if whole && json.trim_ascii() == b"[DONE]" {
            self.complete = true;
        } else if whole && let Ok(part) = serde_json::from_slice::<Part>(json) {
            let last = part
                .kind
                .as_deref()
                .is_some_and(|kind| LAST.contains(&kind));
            self.complete |= last || !self.stream;
            let inner = [part.message, part.response].into_iter().flatten();
            let counts = inner.filter_map(|inner| inner.usage).chain(part.usage);
            for counts in counts {
                self.tokens.add(&counts);
            }
        }
        self.held.clear();
    }
}

impl Tokens {
    /// Later counts replace earlier ones: a stream gives running totals.
    fn add(&mut self, counts: &Counts) {
        let positive = |count: Option<i64>| count.filter(|&count| count >= 0);
        if let Some(prompt) = positive(counts.prompt) {
            self.input = Some(prompt);
        } else if let Some(input) = positive(counts.input) {
            // Messages counts the cached part of a prompt apart; the other forms include it.
            let cached = [counts.cache_written, counts.cache_read];
            let cached = cached.into_iter().filter_map(positive);
            self.input = Some(cached.fold(input, i64::saturating_add));
        }
        let details = [&counts.prompt_details, &counts.input_details];
        let part = |own: Option<i64>, of: fn(&Details) -> Option<i64>| {
            let inside = details.into_iter().flatten().find_map(of);
            positive(own).or_else(|| positive(inside))
        };
        self.cache_read = part(counts.cache_read, |all| all.read).or(self.cache_read);
        let written = part(counts.cache_written, |all| all.written);
        self.cache_written = written.or(self.cache_written);
        let output = positive(counts.completion).or_else(|| positive(counts.output));
        self.output = output.or(self.output);
    }
}

#[cfg(test)]
mod tests {
    use super::{MOST, Meter, Tokens};

    fn read(stream: bool, parts: &[&[u8]]) -> Tokens {
        let mut meter = Meter::new(stream);
        for part in parts {
            meter.pass(part);
        }
        meter.end()
    }

    const fn tokens(input: i64, output: i64) -> Tokens {
        Tokens {
            input: Some(input),
            output: Some(output),
            cache_read: None,
            cache_written: None,
        }
    }

    #[test]
    fn mgw_012_each_form_of_stream_gives_its_counts() {
        let chat = b"data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3}}\n\ndata: [DONE]\n\n";
        for cut in 0..chat.len() {
            let (start, end) = chat.split_at(cut);
            assert_eq!(read(true, &[start, end]), tokens(7, 3), "cut at {cut}");
        }
        let messages: [&[u8]; 2] = [
            b"event: message_start\ndata: {\"message\":{\"usage\":{\"input_tokens\":5,\"cache_read_input_tokens\":4,\"output_tokens\":1}}}\n\n",
            b"event: message_delta\ndata: {\"usage\":{\"output_tokens\":9}}\n\n",
        ];
        let cached = Tokens {
            cache_read: Some(4),
            ..tokens(9, 9)
        };
        assert_eq!(read(true, &messages), cached);
        let responses =
            b"data: {\"response\":{\"usage\":{\"input_tokens\":2,\"output_tokens\":6}}}\r\n\r\n";
        assert_eq!(read(true, &[responses]), tokens(2, 6));
    }

    #[test]
    fn mgw_012_the_last_event_completes_a_stream() {
        for (last, complete) in [
            ("data: [DONE]\n", true),
            ("data: {\"type\":\"message_stop\"}\n", true),
            (
                "data: {\"type\":\"response.completed\",\"response\":{}}\n",
                true,
            ),
            ("data: {\"type\":\"ping\"}\n", false),
        ] {
            let mut meter = Meter::new(true);
            meter.pass(last.as_bytes());
            assert_eq!(meter.complete(), complete, "{last}");
        }
    }

    #[test]
    fn an_answer_in_one_piece_gives_its_counts() {
        let body = b"{\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":2}}";
        assert_eq!(read(false, &[&body[..9], &body[9..]]), tokens(1, 2));
        let both = b"{\"usage\":{\"prompt_tokens\":1,\"input_tokens\":1,\"completion_tokens\":2,\"output_tokens\":2}}";
        assert_eq!(read(false, &[both]), tokens(1, 2));
    }

    #[test]
    fn mgw_014_the_cached_part_of_a_prompt_stays_apart() {
        for body in [
            r#"{"usage":{"prompt_tokens":9,"completion_tokens":2,"prompt_tokens_details":{"cached_tokens":4,"cache_write_tokens":3}}}"#,
            r#"{"usage":{"input_tokens":9,"output_tokens":2,"input_tokens_details":{"cached_tokens":4,"cache_write_tokens":3}}}"#,
            r#"{"usage":{"input_tokens":2,"output_tokens":2,"cache_read_input_tokens":4,"cache_creation_input_tokens":3}}"#,
        ] {
            let parts = Tokens {
                cache_read: Some(4),
                cache_written: Some(3),
                ..tokens(9, 2)
            };
            assert_eq!(read(false, &[body.as_bytes()]), parts, "{body}");
        }
        let none =
            br#"{"usage":{"prompt_tokens":9,"completion_tokens":2,"prompt_tokens_details":null}}"#;
        assert_eq!(read(false, &[none]), tokens(9, 2));
    }

    #[test]
    fn an_answer_that_cannot_be_read_has_unknown_counts() {
        let long = vec![b'a'; MOST + 1];
        assert_eq!(read(false, &[&long]), Tokens::default());
        assert_eq!(read(true, &[b"data: {\n: ping\n"]), Tokens::default());
        let after: &[u8] = b"\ndata: {\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}\n";
        assert_eq!(read(true, &[&long, after]), tokens(1, 1));
    }
}
