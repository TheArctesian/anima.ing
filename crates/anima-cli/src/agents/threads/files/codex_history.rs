//! A bounded, separate transcript excerpt from a verified local Codex rollout.

use std::collections::BTreeSet;
use std::io::{self, BufRead, BufReader, Read as _};
use std::ops::ControlFlow;

use agent_threads::{Source, ThreadReader};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use super::super::shown::ShownEntry;
use super::{SessionFile, open_no_link};

const MAX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_LINE: u64 = 512 * 1024;
const MAX_DISPLAY_BYTES: usize = 256 * 1024;
const MAX_TURNS: usize = 40;
const MAX_ENTRIES: usize = 600;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetainedCodex {
    format: &'static str,
    pub session: String,
    pub turns: Vec<RetainedTurn>,
    pub limited: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetainedTurn {
    pub source_turn: String,
    pub entries: Vec<ShownEntry>,
}

/// Reads a verified prefix of complete Codex turns. The session value never names a path.
///
/// # Errors
/// A file outside the existing session-file authority, a mismatched header, or an I/O error.
pub fn retained_codex(file: &SessionFile, session: &str) -> io::Result<RetainedCodex> {
    if file.source != Source::Codex
        || Uuid::parse_str(session).is_err()
        || !file.name.ends_with(&format!("-{session}"))
    {
        return Err(invalid());
    }
    let file = open_no_link(&file.path)?;
    let limited = file.metadata()?.len() > MAX_BYTES;
    scan(&mut BufReader::new(file.take(MAX_BYTES)), session, limited)
}

fn scan(input: &mut impl BufRead, session: &str, limited: bool) -> io::Result<RetainedCodex> {
    let mut line = Vec::new();
    let Some((header, true)) = complete_line(input, &mut line)? else {
        return Err(invalid());
    };
    if header["type"] != "session_meta" || header["payload"]["id"].as_str() != Some(session) {
        return Err(invalid());
    }

    let mut excerpt = RetainedCodex {
        format: "codex_retained",
        session: session.to_owned(),
        turns: Vec::new(),
        limited,
    };
    let mut boundaries = TurnBoundaries::default();
    let mut used = 0;
    let mut entries = 0;
    while let Some((record, full)) = complete_line(input, &mut line)? {
        if !full || !record.is_object() || record["type"] == "session_meta" {
            excerpt.limited = true;
            break;
        }
        match boundaries.accept(&record, &line, session)? {
            ControlFlow::Continue(Some(turn)) => {
                used += serde_json::to_vec(&turn)?.len();
                entries += turn.entries.len();
                if used > MAX_DISPLAY_BYTES
                    || entries > MAX_ENTRIES
                    || excerpt.turns.len() >= MAX_TURNS
                {
                    excerpt.limited = true;
                    break;
                }
                excerpt.turns.push(turn);
            }
            ControlFlow::Continue(None) => {}
            ControlFlow::Break(()) => {
                excerpt.limited = true;
                break;
            }
        }
    }
    excerpt.limited |= boundaries.pending.is_some();
    Ok(excerpt)
}

#[derive(Default)]
struct TurnBoundaries {
    pending: Option<Pending>,
    identified: BTreeSet<String>,
}

impl TurnBoundaries {
    fn accept(
        &mut self,
        record: &Value,
        line: &[u8],
        session: &str,
    ) -> io::Result<ControlFlow<(), Option<RetainedTurn>>> {
        let fields = &record["payload"];
        if fields
            .get("thread_id")
            .is_some_and(|id| id.as_str() != Some(session))
        {
            return Err(invalid());
        }
        let kind = (record["type"] == "event_msg")
            .then(|| fields["type"].as_str())
            .flatten();
        let named = fields["turn_id"].as_str();
        if kind == Some("task_started") {
            let Some(turn) = named.filter(|turn| valid_turn(turn)) else {
                return Ok(ControlFlow::Break(()));
            };
            if !self.identified.insert(turn.to_owned()) {
                return Err(invalid());
            }
            if self.pending.is_some() {
                return Ok(ControlFlow::Break(()));
            }
            self.pending = Some(Pending {
                turn: turn.to_owned(),
                reader: ThreadReader::new(Source::Codex),
            });
        }
        let ending = matches!(kind, Some("task_complete" | "turn_aborted"));
        let Some(current) = &mut self.pending else {
            return Ok(if ending {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(None)
            });
        };
        if fields
            .get("turn_id")
            .is_some_and(|id| id.as_str() != Some(current.turn.as_str()))
        {
            return Ok(ControlFlow::Break(()));
        }
        current.reader.feed(line);
        Ok(match kind {
            Some("task_complete") if named.is_some() => {
                match self.pending.take().and_then(Pending::completed) {
                    Some(turn) => ControlFlow::Continue(Some(turn)),
                    None => ControlFlow::Break(()),
                }
            }
            Some("task_complete" | "turn_aborted") => ControlFlow::Break(()),
            _ => ControlFlow::Continue(None),
        })
    }
}

fn complete_line(
    input: &mut impl BufRead,
    line: &mut Vec<u8>,
) -> io::Result<Option<(Value, bool)>> {
    line.clear();
    if input.take(MAX_LINE + 1).read_until(b'\n', line)? == 0 {
        return Ok(None);
    }
    if line.last() != Some(&b'\n') || (line.len() as u64) > MAX_LINE {
        return Ok(Some((Value::Null, false)));
    }
    Ok(Some(match serde_json::from_slice(line) {
        Ok(value) => (value, true),
        Err(_) => (Value::Null, false),
    }))
}

fn valid_turn(turn: &str) -> bool {
    !turn.is_empty()
        && turn.len() <= 128
        && turn
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "the Codex rollout does not name this session",
    )
}

struct Pending {
    turn: String,
    reader: ThreadReader,
}

impl Pending {
    fn completed(self) -> Option<RetainedTurn> {
        let thread = self.reader.finish();
        if thread.dropped != 0 {
            return None;
        }
        Some(RetainedTurn {
            source_turn: self.turn,
            entries: thread.entries.iter().map(ShownEntry::of).collect(),
        })
    }
}

#[cfg(test)]
mod tests;
