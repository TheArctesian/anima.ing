//! The names and the text of an import: the bot name made from a name of the source, the name of
//! a field that stays behind, the files that are never read, and the instructions with no control
//! character (THR-263, THR-292). Pure.

use std::collections::BTreeSet;

use crate::fleet::bots::definition::NAME_MAX;

/// The most characters of the name of a field that stays behind.
const FIELD_MAX: usize = 40;
/// A run of this many letters and digits with no separator looks like a value, not a name.
const VALUE_RUN: usize = 20;

/// More digits than this in one name look like a value too: a UUID or a key in parts with
/// separators, pasted as a key (TH224, finding 5).
const VALUE_DIGITS: usize = 8;
/// The most characters of a path of a file.
const PATH_MAX: usize = 1024;

/// The last segment of `path`.
pub(super) fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The file name of `path` without `suffix`, or without its last extension.
pub(super) fn stem<'a>(path: &'a str, suffix: &str) -> &'a str {
    let name = file_name(path);
    (name.strip_suffix(suffix))
        .filter(|_| !suffix.is_empty())
        .or_else(|| name.rsplit_once('.').map(|(stem, _)| stem))
        .unwrap_or(name)
}

/// Whether the file name of `path` has the extension `extension`, in any case.
pub(super) fn has_extension(path: &str, extension: &str) -> bool {
    std::path::Path::new(file_name(path))
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}

/// Whether `path` is relative, holds no `..` or empty segment and no control character.
pub(super) fn is_relative_path(path: &str) -> bool {
    !path.is_empty()
        && path.chars().count() <= PATH_MAX
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|segment| !matches!(segment, "" | "." | ".."))
}

/// Whether a file at `path` may hold a secret, so that it is never parsed: `.env*`, `auth*.json`,
/// a name with `token` or `credential`, a key (`*.pem`, `*.key`), and each file under a folder
/// `credentials/`, `sessions/` or `vault/`. Hermes keeps its keys in `.env` and in a JSON file named `auth`.
pub(super) fn may_hold_a_secret(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let name = file_name(&lower);
    let in_secret_folder = lower
        .split('/')
        .rev()
        .skip(1)
        .any(|folder| matches!(folder, "credentials" | "sessions" | "vault"));
    in_secret_folder
        || name.starts_with(".env")
        || (name.starts_with("auth") && has_extension(name, "json"))
        || name.contains("token")
        || name.contains("credential")
        || has_extension(name, "pem")
        || has_extension(name, "key")
}

/// The name of a field as `left_out` may show it: letters, digits, `_`, `-` and `.`, a letter
/// first, at most 40 characters, no long run and not many digits, which look like a value. A field
/// name that a source wrote can itself be a secret pasted as a key: such a name is never shown.
pub(super) fn field(name: &str) -> String {
    let fits = name.chars().count() <= FIELD_MAX
        && name.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        && name
            .split(['_', '-', '.'])
            .all(|run| run.chars().count() < VALUE_RUN)
        && name.chars().filter(char::is_ascii_digit).count() <= VALUE_DIGITS;
    if fits {
        name.to_owned()
    } else {
        "a field with an unusual name".to_owned()
    }
}

/// `text` with each control character other than a line end and a tab removed, line ends made
/// `\n`, and the space around it trimmed.
pub(super) fn plain(text: &str) -> String {
    let unified = text.replace("\r\n", "\n");
    let kept: String = unified
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect();
    kept.trim().to_owned()
}

/// A valid bot name (THR-263) from a name of the source: lower case, each other character a
/// hyphen, a letter first and at most 32 characters. `bot` when nothing is left.
pub(super) fn bot_name(source: &str) -> String {
    let mut name = String::new();
    for c in source.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            name.push(c);
        } else if !name.is_empty() && !name.ends_with('-') {
            name.push('-');
        }
    }
    let name = name.trim_matches('-');
    let name = if name.starts_with(|c: char| c.is_ascii_lowercase()) {
        name.to_owned()
    } else if name.is_empty() {
        "bot".to_owned()
    } else {
        format!("bot-{name}")
    };
    cut(&name, NAME_MAX)
}

/// `name` cut to `most` characters with no hyphen at the end.
fn cut(name: &str, most: usize) -> String {
    let cut: String = name.chars().take(most).collect();
    cut.trim_end_matches('-').to_owned()
}

/// `name`, or `name-2`, `name-3` and so on, whichever no earlier draft took; it is then taken.
pub(super) fn unique(name: &str, taken: &mut BTreeSet<String>) -> String {
    let mut candidate = name.to_owned();
    let mut number = 1_usize;
    while taken.contains(&candidate) {
        number += 1;
        let suffix = format!("-{number}");
        candidate = format!(
            "{}{suffix}",
            cut(name, NAME_MAX.saturating_sub(suffix.len()))
        );
    }
    taken.insert(candidate.clone());
    candidate
}
