//! The end of the Docker output of a failed apply, as the daemon may put it in the log of the item
//! (contract K10 Section 7, container types; R-NEW-applyprogress). Each value of the environment
//! file becomes `[hidden]` before the text leaves this program (LOG-007).
use anima_applications_wire::MAX_OUTPUT_BYTES;

/// A value shorter than this is not hidden: it would hide words of the output, and a secret is longer.
const SHORTEST_VALUE: usize = 4;
const HIDDEN: &str = "[hidden]";
const MAX_LINES: usize = 40;
const MAX_LINE_BYTES: usize = 400;

/// The redacted end of `raw`, or `None` when nothing is left. A `raw` of `truncated` output starts
/// inside a line, which can be the end of a value: that first line is left out.
pub(super) fn redacted(raw: &[u8], environment: &[u8], truncated: bool) -> Option<String> {
    let mut text = without_escapes(&String::from_utf8_lossy(raw));
    if truncated {
        text.drain(..text.find('\n').map_or(text.len(), |end| end + 1));
    }
    for value in values(environment) {
        text = text.replace(&value, HIDDEN);
    }
    let lines: Vec<String> = text
        .lines()
        .map(visible)
        .filter(|line| !line.trim().is_empty())
        .collect();
    let mut kept = String::new();
    for line in lines.iter().rev().take(MAX_LINES) {
        if kept.len() + line.len() + 1 > MAX_OUTPUT_BYTES {
            break;
        }
        kept.insert(0, '\n');
        kept.insert_str(0, line);
    }
    (!kept.is_empty()).then_some(kept)
}

/// The values of the environment file in each form that Compose can print, the longest first, so
/// that no part of a longer value stays: as written, without quotes or an inline comment, with
/// its escapes read, each line of a value of several lines, and each literal part around `${...}`.
fn values(environment: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(environment);
    let mut found = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let line = line.trim();
        let line = line.strip_prefix("export ").unwrap_or(line);
        if line.starts_with('#') {
            continue;
        }
        let Some((_, value)) = line.split_once('=') else {
            continue;
        };
        let mut value = value.trim().to_owned();
        if let Some(quote) = value.chars().next().filter(|c| matches!(c, '"' | '\''))
            && !(value.len() > 1 && value.ends_with(quote))
        {
            for more in lines.by_ref() {
                value.push('\n');
                value.push_str(more);
                if more.trim_end().ends_with(quote) {
                    break;
                }
            }
        }
        forms(&value, &mut found);
    }
    found.retain(|value| value.chars().count() >= SHORTEST_VALUE);
    found.sort_by_key(|value| std::cmp::Reverse(value.len()));
    found.dedup();
    found
}

fn forms(value: &str, found: &mut Vec<String>) {
    let bare = unquoted(value);
    let read = if value.starts_with('"') {
        bare.replace("\\n", "\n")
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else {
        bare.to_owned()
    };
    let uncommented = if value.starts_with(['"', '\'']) {
        read.clone()
    } else {
        read.split(" #")
            .next()
            .unwrap_or(&read)
            .trim_end()
            .to_owned()
    };
    let parts: Vec<String> = [value, bare, read.as_str(), uncommented.as_str()]
        .into_iter()
        .flat_map(|form| {
            let mut each = vec![form.to_owned()];
            each.extend(form.lines().map(str::to_owned));
            each.extend(literals(form));
            each
        })
        .collect();
    found.extend(parts);
}

/// The literal parts of a value around each `${...}` and `$NAME` that Compose fills in.
fn literals(value: &str) -> Vec<String> {
    value
        .replace("$$", "$")
        .split("${")
        .flat_map(|part| {
            let rest = part.split_once('}').map_or(part, |(_, rest)| rest);
            rest.split('$').map(str::to_owned).collect::<Vec<_>>()
        })
        .collect()
}

fn unquoted(value: &str) -> &str {
    ['"', '\'']
        .iter()
        .find_map(|quote| {
            value
                .strip_prefix(*quote)
                .and_then(|rest| rest.strip_suffix(*quote))
        })
        .unwrap_or(value)
}

/// The text without terminal escape sequences: the colour and cursor movement of Compose (CSI) and
/// the titles and links of a terminal (OSC, up to its BEL or ESC backslash).
fn without_escapes(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            kept.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => while chars.next().is_some_and(|c| !c.is_ascii_alphabetic()) {},
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == '\u{7}' || (c == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            _ => (),
        }
    }
    kept
}

/// One line with no control character other than the tab, cut at a character boundary.
fn visible(line: &str) -> String {
    let mut kept: String = line
        .rsplit('\r')
        .next()
        .unwrap_or(line)
        .chars()
        .filter(|&c| c == '\t' || !c.is_control())
        .collect();
    let mut cut = kept.len().min(MAX_LINE_BYTES);
    while !kept.is_char_boundary(cut) {
        cut -= 1;
    }
    kept.truncate(cut);
    kept
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::redacted;

    #[test]
    fn a_value_of_the_environment_file_never_leaves_the_program() {
        let output = b"\x1b[31mError\x1b[0m: connect to db with p4ssw0rd-x failed\nusing \"quoted secret\"\n";
        let environment = b"# note\nexport PASSWORD=p4ssw0rd-x\nNAME=\"quoted secret\"\nPORT=80\n";
        let text = redacted(output, environment, false).expect("some output");
        assert_eq!(
            text,
            "Error: connect to db with [hidden] failed\nusing [hidden]\n"
        );
    }

    #[test]
    fn only_the_end_of_a_long_output_is_kept() {
        let output = (0..100).fold(String::new(), |mut text, line| {
            let _ = writeln!(text, "line {line}");
            text
        });
        let text = redacted(output.as_bytes(), b"", false).expect("some output");
        assert!(text.starts_with("line 60\n"), "{text}");
        assert!(text.ends_with("line 99\n"));
        assert_eq!(redacted(b"\n \n", b"", false), None);
    }

    #[test]
    fn each_form_of_a_value_is_hidden_and_a_cut_line_is_left_out() {
        let environment =
            b"A=s3cret-one # note\nB=\"first-line\nsecond-line\"\nC=pre-${A}-post-part\n";
        let output = b"et-cut-value tail\nuses s3cret-one and first-line and second-line\nand pre-x-post-part\n";
        let text = redacted(output, environment, true).expect("some output");
        assert_eq!(
            text,
            "uses [hidden] and [hidden] and [hidden]\nand [hidden]x[hidden]\n"
        );
    }
}
