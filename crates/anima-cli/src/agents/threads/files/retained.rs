//! Bounds and display shape of separate provider session excerpts.

use serde::Serialize;
use serde_json::Value;
use std::io::{self, BufRead};

use super::super::shown::ShownEntry;

pub(super) const MAX_BYTES: u64 = 4 * 1024 * 1024;
pub(super) const MAX_LINE: u64 = 512 * 1024;
const MAX_DISPLAY_BYTES: usize = 256 * 1024;
const MAX_TURNS: usize = 40;
const MAX_ENTRIES: usize = 600;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetainedSession {
    pub(super) format: &'static str,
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

impl RetainedSession {
    pub(super) fn collect(
        &mut self,
        turn: RetainedTurn,
        used: &mut usize,
        entries: &mut usize,
    ) -> io::Result<bool> {
        *used += serde_json::to_vec(&turn)?.len();
        *entries += turn.entries.len();
        if *used > MAX_DISPLAY_BYTES || *entries > MAX_ENTRIES || self.turns.len() >= MAX_TURNS {
            self.limited = true;
            return Ok(false);
        }
        self.turns.push(turn);
        Ok(true)
    }
}

pub(super) fn complete_line(
    input: &mut impl BufRead,
    line: &mut Vec<u8>,
) -> io::Result<Option<(Value, bool)>> {
    line.clear();
    if io::Read::take(input, MAX_LINE + 1).read_until(b'\n', line)? == 0 {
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
