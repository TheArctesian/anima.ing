//! The log of a job as the hub gets it (K10 Section 7): text from the job, never an instruction
//! (SF-010). Each line loses its control and direction characters, each value that the daemon
//! knows to be secret, and each secret that the redaction finds; then it is cut at 4096 bytes.

use daemon_core::work::socket::MAX_OUTPUT_LINE_BYTES;
use redaction::REDACTED;

/// The most bytes of the log part of one report.
pub(super) const MAX_PART_BYTES: usize = 64 * 1024;

/// The characters that change the direction of text (Trojan Source).
fn turns(character: char) -> bool {
    matches!(
        character,
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

/// One clean line, with its end. `hidden` holds the values that the job had, such as the JIT
/// configuration; none of them reaches the hub.
pub(super) fn clean(line: &str, hidden: &[&str]) -> String {
    let mut text: String = line
        .chars()
        .filter(|character| *character == '\t' || !(character.is_control() || turns(*character)))
        .collect();
    for value in hidden.iter().filter(|value| value.len() >= 8) {
        text = text.replace(value, REDACTED);
    }
    let mut text = redaction::redact_text(&text);
    let mut end = text.len().min(MAX_OUTPUT_LINE_BYTES - 1);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text.push('\n');
    text
}

/// The log that waits for the hub, and the count of bytes that the hub holds.
#[derive(Default)]
pub(super) struct Log {
    pub(super) sent: u64,
    waiting: String,
}

impl Log {
    pub(super) fn add(&mut self, line: &str) {
        // A job that writes faster than the hub takes loses lines, not the memory of the daemon.
        if self.waiting.len() + line.len() <= 4 * MAX_PART_BYTES {
            self.waiting.push_str(line);
        }
    }

    /// The next part, at most [`MAX_PART_BYTES`], on a line end when it can.
    pub(super) fn part(&self) -> Option<daemon_core::wire::LogPart> {
        if self.waiting.is_empty() {
            return None;
        }
        let mut end = self.waiting.len().min(MAX_PART_BYTES);
        while !self.waiting.is_char_boundary(end) {
            end -= 1;
        }
        if let Some(line_end) = self.waiting[..end].rfind('\n') {
            end = line_end + 1;
        }
        Some(daemon_core::wire::LogPart {
            from: self.sent,
            text: self.waiting[..end].to_owned(),
        })
    }

    /// The hub took the report with `part`; `end` is the end of its log when it says it.
    pub(super) fn taken(&mut self, part: Option<&daemon_core::wire::LogPart>, end: Option<u64>) {
        let Some(part) = part else {
            if let Some(end) = end {
                self.sent = end;
            }
            return;
        };
        let length = part.text.len() as u64;
        match end {
            Some(end) if end != part.from + length => self.sent = end,
            _ => {
                self.sent = part.from + length;
                self.waiting.drain(..part.text.len());
            }
        }
    }
}
