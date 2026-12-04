//! Separate completed turns from one session-bound Claude Code file.

use std::collections::BTreeSet;
use std::io::{self, BufReader, Read as _};

use agent_threads::{EntryKind, Source, Thread, ThreadReader};
use serde_json::Value;
use uuid::Uuid;

use super::super::shown::ShownEntry;
use super::retained::{MAX_BYTES, RetainedSession, RetainedTurn, complete_line};
use super::{SessionFile, open_no_link};

/// Reads only completed, session-bound turns of the selected Claude Code file.
///
/// # Errors
/// An unsafe file, invalid session identity, foreign record, or I/O error.
pub fn retained_claude(file: &SessionFile, session: &str) -> io::Result<RetainedSession> {
    if file.source != Source::ClaudeCode
        || file.name != session
        || Uuid::parse_str(session).is_err()
    {
        return Err(invalid());
    }
    let file = open_no_link(&file.path)?;
    let limited = file.metadata()?.len() > MAX_BYTES;
    scan(BufReader::new(file.take(MAX_BYTES)), session, limited)
}

fn scan(mut input: impl io::BufRead, session: &str, limited: bool) -> io::Result<RetainedSession> {
    let mut excerpt = RetainedSession {
        format: "claude_retained",
        session: session.to_owned(),
        turns: Vec::new(),
        limited,
    };
    let mut line = Vec::new();
    let mut reader = ThreadReader::new(Source::ClaudeCode);
    let mut in_turn = false;
    let mut bound = false;
    let mut completions = BTreeSet::new();
    let mut used = 0;
    let mut entries = 0;
    while let Some((record, full)) = complete_line(&mut input, &mut line)? {
        if !full || !record.is_object() {
            excerpt.limited = true;
            break;
        }
        if !chat_record(&record, session)? {
            continue;
        }
        bound = true;
        in_turn = true;
        reader.feed(&line);
        let Some(id) = completion(&record)? else {
            continue;
        };
        if !completions.insert(id) {
            return Err(invalid());
        }
        let completed = std::mem::replace(&mut reader, ThreadReader::new(Source::ClaudeCode));
        let Some(turn) = turn_of(&completed.finish(), id) else {
            excerpt.limited = true;
            break;
        };
        if !excerpt.collect(turn, &mut used, &mut entries)? {
            break;
        }
        in_turn = false;
    }
    if !bound {
        return Err(invalid());
    }
    excerpt.limited |= in_turn;
    Ok(excerpt)
}

fn chat_record(record: &Value, session: &str) -> io::Result<bool> {
    let session_id = record.get("sessionId");
    let matches_session = session_id.and_then(Value::as_str) == Some(session);
    if session_id.is_some() && !matches_session {
        return Err(invalid());
    }
    if !matches!(record["type"].as_str(), Some("user" | "assistant"))
        || record["isSidechain"] == true
        || record["isMeta"] == true
    {
        return Ok(false);
    }
    if !matches_session || !record["message"].is_object() {
        return Err(invalid());
    }
    Ok(true)
}

fn completion(record: &Value) -> io::Result<Option<Uuid>> {
    if record["type"] != "assistant"
        || !matches!(
            record["message"]["stop_reason"].as_str(),
            Some("end_turn" | "stop_sequence")
        )
    {
        return Ok(None);
    }
    let raw = record["uuid"].as_str().ok_or_else(invalid)?;
    Uuid::parse_str(raw).map(Some).map_err(|_| invalid())
}

fn turn_of(thread: &Thread, completion: Uuid) -> Option<RetainedTurn> {
    let entries = &thread.entries;
    if thread.dropped != 0
        || !matches!(entries.first()?.kind, EntryKind::Prompt { .. })
        || !matches!(entries.last()?.kind, EntryKind::TurnEnd { stopped: false })
        || entries[..entries.len() - 1]
            .iter()
            .any(|entry| matches!(entry.kind, EntryKind::TurnEnd { .. } | EntryKind::Compacted))
    {
        return None;
    }
    Some(RetainedTurn {
        source_turn: completion.to_string(),
        entries: entries.iter().map(ShownEntry::of).collect(),
    })
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "the Claude Code file does not name this session",
    )
}

#[cfg(test)]
mod tests;
