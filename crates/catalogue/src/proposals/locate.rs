//! The place of a value in the text of a JSON file, so that a proposal changes the value and keeps
//! each other byte of a file that a person wrote. The text was read as JSON before; a text that
//! is not JSON gives no place.

use std::ops::Range;

fn space(bytes: &[u8], mut at: usize) -> usize {
    while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
        at += 1;
    }
    at
}

/// The end of the string that starts at `at`, after its closing quote.
fn string_end(bytes: &[u8], at: usize) -> Option<usize> {
    let mut escaped = false;
    for (offset, byte) in bytes.get(at + 1..)?.iter().enumerate() {
        match (escaped, byte) {
            (true, _) => escaped = false,
            (false, b'\\') => escaped = true,
            (false, b'"') => return Some(at + offset + 2),
            (false, _) => {}
        }
    }
    None
}

/// The end of the value that starts at `at`.
fn value_end(bytes: &[u8], at: usize) -> Option<usize> {
    match bytes.get(at)? {
        b'"' => string_end(bytes, at),
        b'{' | b'[' => {
            let mut depth = 0_usize;
            let mut index = at;
            while index < bytes.len() {
                match bytes[index] {
                    b'"' => index = string_end(bytes, index)? - 1,
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(index + 1);
                        }
                    }
                    _ => {}
                }
                index += 1;
            }
            None
        }
        _ => {
            let length = bytes[at..]
                .iter()
                .position(|byte| b",}] \t\r\n".contains(byte))
                .unwrap_or(bytes.len() - at);
            Some(at + length)
        }
    }
}

/// The key and the value of each member of the object or each element of the array at `span`.
fn children<'a>(text: &'a str, span: &Range<usize>) -> Vec<(Option<&'a str>, Range<usize>)> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = space(bytes, span.start + 1);
    while at < span.end - 1 {
        let mut key = None;
        if bytes[span.start] == b'{' {
            let Some(key_end) = string_end(bytes, at) else {
                break;
            };
            key = Some(&text[at + 1..key_end - 1]);
            at = space(bytes, space(bytes, key_end) + 1);
        }
        let Some(end) = value_end(bytes, at) else {
            break;
        };
        found.push((key, at..end));
        at = space(bytes, end);
        at = space(bytes, at + usize::from(bytes.get(at) == Some(&b',')));
    }
    found
}

/// The value of `key` in the object at `object`.
pub(super) fn member(text: &str, object: &Range<usize>, key: &str) -> Option<Range<usize>> {
    (children(text, object).into_iter())
        .find_map(|(name, span)| (name == Some(key)).then_some(span))
}

/// The value at `path`, from the object of the whole text.
pub(super) fn at(text: &str, path: &[&str]) -> Option<Range<usize>> {
    let start = space(text.as_bytes(), 0);
    let root = start..value_end(text.as_bytes(), start)?;
    path.iter()
        .try_fold(root, |object, key| member(text, &object, key))
}

/// Each element of the array at `array`.
pub(super) fn elements(text: &str, array: &Range<usize>) -> Vec<Range<usize>> {
    children(text, array)
        .into_iter()
        .map(|(_, span)| span)
        .collect()
}
