//! The reference to one session (K8 Section 13.1, THR-287): the program, the identifier of the
//! session, its title cleaned and capped (OD-THR13) and its first and last time. It holds no
//! prompt, reply or tool text and no path: the project is the name of its repository, which the
//! daemon adds after its exclusion check (AIS-008, AIS-023).

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use daemon_core::agent_usage::is_session_id;
use daemon_core::wire::{MOST_SESSION_REFERENCES, SessionReference};

use crate::{Source, TITLE_LENGTH, Thread};

/// The name of a program on the wire (`program` of K8 Section 13).
#[must_use]
pub const fn program_name(source: Source) -> &'static str {
    match source {
        Source::ClaudeCode => "claude_code",
        Source::Codex => "codex",
    }
}

/// The program of a wire name; `None` for a name that K8 Section 13 does not know.
#[must_use]
pub fn program(name: &str) -> Option<Source> {
    match name {
        "claude_code" => Some(Source::ClaudeCode),
        "codex" => Some(Source::Codex),
        _ => None,
    }
}

/// The reference of a session read from its start and its end (`glance`), with no project.
/// `modified` is the time the file last changed, for a file whose lines name no time. `None`
/// when the session has no identifier that the wire takes, or no time at all.
#[must_use]
pub fn reference(
    source: Source,
    thread: &Thread,
    modified: Option<DateTime<Utc>>,
) -> Option<SessionReference> {
    let id = thread.id.as_deref().filter(|id| is_session_id(id))?;
    let activity = thread.last.or(modified)?;
    let started = thread.started.unwrap_or(activity).min(activity);
    Some(SessionReference {
        local_model: None,
        program: program_name(source).to_owned(),
        id: id.to_owned(),
        repository: None,
        title: thread
            .title
            .as_deref()
            .map_or_else(String::new, clean_title),
        started_at: started,
        activity_at: activity,
    })
}

/// `title` with no control or format character (a bidirectional override cannot turn the row
/// of a different screen), its blanks made one space, at most [`TITLE_LENGTH`] characters.
#[must_use]
pub fn clean_title(title: &str) -> String {
    let words = title
        .split(|ch: char| ch.is_whitespace() || ch.is_control() || is_format(ch))
        .filter(|word| !word.is_empty());
    let mut cleaned = String::new();
    for word in words {
        if !cleaned.is_empty() {
            cleaned.push(' ');
        }
        cleaned.push_str(word);
    }
    cleaned
        .chars()
        .take(TITLE_LENGTH)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// The invisible characters that change the order or the joins of text (Unicode class Cf).
const fn is_format(ch: char) -> bool {
    matches!(ch,
        '\u{00AD}' | '\u{061C}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}'
        | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{206F}' | '\u{FEFF}' | '\u{FFF9}'..='\u{FFFB}')
}

/// The list the hub takes: one row for each program and identifier (the newest wins), at most
/// [`MOST_SESSION_REFERENCES`], the newest by activity first.
#[must_use]
pub fn newest(mut rows: Vec<SessionReference>) -> Vec<SessionReference> {
    rows.sort_by(|a, b| {
        b.activity_at
            .cmp(&a.activity_at)
            .then_with(|| (&a.program, &a.id).cmp(&(&b.program, &b.id)))
    });
    let mut seen = BTreeSet::new();
    rows.retain(|row| seen.insert((row.program.clone(), row.id.clone())));
    rows.truncate(MOST_SESSION_REFERENCES);
    rows
}
