//! Keeps the key of an upstream out of an answer (MGW-005). A provider can quote a key in an
//! error, also in an answer that it calls good.

use axum::body::Bytes;
use serde_json::Value;

use crate::fleet::credentials::Secret;

/// The answer holds the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Leak;

/// Looks at the parts of one answer. It holds back only an end that can be the start of the key.
pub(super) struct Guard {
    key: Secret,
    held: Vec<u8>,
}

impl Guard {
    pub const fn new(key: Secret) -> Self {
        Self {
            key,
            held: Vec::new(),
        }
    }

    /// What can go on now.
    pub fn pass(&mut self, part: Bytes) -> Result<Bytes, Leak> {
        let key = self.key.expose();
        let whole = if self.held.is_empty() {
            part
        } else {
            self.held.extend_from_slice(&part);
            Bytes::from(std::mem::take(&mut self.held))
        };
        if contains(&whole, key) {
            return Err(Leak);
        }
        let most = whole.len().min(key.len().saturating_sub(1));
        let held = (1..=most).rev().find(|&end| whole.ends_with(&key[..end]));
        let free = whole.len() - held.unwrap_or(0);
        self.held.extend_from_slice(&whole[free..]);
        Ok(whole.slice(..free))
    }

    /// The end that was held back, when no more parts come.
    pub fn rest(&mut self) -> Bytes {
        std::mem::take(&mut self.held).into()
    }

    /// Whether an error in JSON holds the key, also when the key is written with escapes.
    pub fn in_error(&self, text: &[u8]) -> bool {
        let key = self.key.expose();
        let decoded = serde_json::from_slice::<Value>(text);
        contains(text, key) || decoded.map_or(true, |error| quotes(&error, key))
    }
}

fn contains(text: &[u8], key: &[u8]) -> bool {
    !key.is_empty() && text.windows(key.len()).any(|part| part == key)
}

/// The depth is bounded by the parser.
fn quotes(value: &Value, key: &[u8]) -> bool {
    match value {
        Value::String(text) => contains(text.as_bytes(), key),
        Value::Array(items) => items.iter().any(|item| quotes(item, key)),
        Value::Object(members) => members
            .iter()
            .any(|(name, item)| contains(name.as_bytes(), key) || quotes(item, key)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use axum::body::Bytes;

    use super::{Guard, Leak};
    use crate::fleet::credentials::Secret;

    fn guard() -> Guard {
        Guard::new(Secret::new(b"sk-ab+c/d".to_vec()))
    }

    #[test]
    fn mgw_005_a_key_that_is_cut_anywhere_does_not_pass() {
        let answer = b"data: your key sk-ab+c/d is wrong\n";
        for cut in 0..answer.len() {
            let (start, end) = answer.split_at(cut);
            let mut guard = guard();
            let first = guard.pass(Bytes::copy_from_slice(start));
            let passed = first.and_then(|_| guard.pass(Bytes::copy_from_slice(end)));
            assert_eq!(passed, Err(Leak), "cut at {cut}");
        }
    }

    #[test]
    fn mgw_006_only_the_possible_start_of_a_key_waits() {
        let mut guard = guard();
        assert_eq!(
            guard.pass(Bytes::from("data: 1\n\n")).unwrap(),
            "data: 1\n\n"
        );
        assert_eq!(guard.pass(Bytes::from("desks")).unwrap(), "desk");
        assert_eq!(guard.pass(Bytes::from("k-a")).unwrap(), "");
        assert_eq!(guard.pass(Bytes::from("x s")).unwrap(), "sk-ax ");
        assert_eq!(guard.rest(), "s");
    }

    #[test]
    fn mgw_005_an_error_that_writes_the_key_with_escapes_is_found() {
        let guard = guard();
        for error in [
            r#"{"error":"sk-ab+c/d"}"#,
            r#"{"error":{"message":["wrong: sk-ab\u002Bc\/d"]}}"#,
            r#"{"sk-ab\u002bc/d":1}"#,
            "not JSON",
        ] {
            assert!(guard.in_error(error.as_bytes()), "{error}");
        }
        assert!(!guard.in_error(br#"{"error":"The context is too long."}"#));
    }
}
