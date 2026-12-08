//! Whether a text of GitHub mentions a bot, as GitHub itself counts a mention: `@anima-<name>`
//! with no letter, digit or join before or after it, outside code and outside a quote. A quote
//! of an earlier request starts nothing again. Pure; the text is never kept or logged.

/// Whether `text` mentions `handle` (`@anima-<name>`). GitHub logins ignore the case of ASCII
/// letters; each other character must be the same.
pub(super) fn mentions(text: &str, handle: &str) -> bool {
    let mut fence: Option<(char, usize)> = None;
    for line in text.lines() {
        let body = line.trim_start_matches(' ');
        let indent = line.len() - body.len();
        let marker = (indent <= 3).then(|| fence_marker(body)).flatten();
        match (fence, marker) {
            (None, Some(open)) => fence = Some(open),
            (Some((kind, length)), Some((closing, count)))
                if closing == kind && count >= length && body.trim_end().len() == count =>
            {
                fence = None;
            }
            (None, None) if !(indent <= 3 && body.starts_with('>')) => {
                if in_line(line, handle) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// The character and length of a code fence that `body` starts with: 3 or more of "`" or "~".
fn fence_marker(body: &str) -> Option<(char, usize)> {
    let first = body.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let count = body.chars().take_while(|c| *c == first).count();
    (count >= 3).then_some((first, count))
}

/// A mention in one line, with each code span of the line left out.
fn in_line(line: &str, handle: &str) -> bool {
    outside_code(line).iter().any(|part| in_text(part, handle))
}

/// The parts of `line` that are not in a code span: a run of backticks up to the next run of
/// the same length. A run with no partner is text.
fn outside_code(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while let Some(offset) = line[at..].find('`') {
        let open = at + offset;
        let run = line[open..].bytes().take_while(|b| *b == b'`').count();
        let after = open + run;
        match closing(&line[after..], run) {
            Some(end) => {
                parts.push(&line[start..open]);
                start = after + end;
                at = start;
            }
            None => at = after,
        }
    }
    parts.push(&line[start..]);
    parts
}

/// The end (past the run) of the first run of exactly `run` backticks in `rest`.
fn closing(rest: &str, run: usize) -> Option<usize> {
    let bytes = rest.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'`' {
            let length = bytes[index..].iter().take_while(|b| **b == b'`').count();
            if length == run {
                return Some(index + length);
            }
            index += length;
        } else {
            index += 1;
        }
    }
    None
}

/// A character that can be part of a login, an e-mail address or a path next to a handle.
const fn joins(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '@' | '/' | '`')
}

fn in_text(text: &str, handle: &str) -> bool {
    let size = handle.len();
    let bytes = text.as_bytes();
    (0..bytes.len()).any(|start| {
        let Some(found) = text.get(start..start + size) else {
            return false;
        };
        if !found.eq_ignore_ascii_case(handle) {
            return false;
        }
        let before = text[..start].chars().next_back();
        let after = text[start + size..].chars().next();
        !before.is_some_and(joins)
            && !after.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/'))
    })
}
