//! The sign-in pages of the two vendors, read from the output of their own programs. Only the
//! page and the one-time code that are known here are recognized; no other output of a program is
//! passed on. The daemon reads a workspace sign-in with it, the runner of the hub reads a sign-in
//! of the hub itself (K12 Section 8.4), and the hub checks the address again before a client gets it.
use std::collections::BTreeMap;

use zeroize::Zeroizing;

use crate::drive::Program;

/// The page where a person enters the one-time code of Codex.
pub const CODEX_PAGE: &str = "https://auth.openai.com/codex/device";
const CLAUDE_PAGE: &str = "https://claude.com/cai/oauth/authorize";
/// The most output of a sign-in that is read, in bytes.
pub const LARGEST_OUTPUT: usize = 16 * 1024;

/// The fixed arguments of the sign-in of `program`; `None` for one that has no such sign-in.
#[must_use]
pub const fn arguments(program: Program) -> Option<&'static [&'static str]> {
    match program {
        Program::Codex => Some(&["login", "--device-auth"]),
        Program::ClaudeCode => Some(&["auth", "login", "--claudeai"]),
        Program::Grok | Program::Copilot | Program::Opencode => None,
    }
}

/// The one-time code of Codex in `bytes`, when the page and a complete line with the code are there.
#[must_use]
pub fn codex(bytes: &[u8]) -> Option<Zeroizing<String>> {
    let raw = std::str::from_utf8(bytes).ok()?;
    let mut plain = Zeroizing::new(String::new());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.next()? != '[' {
                return None;
            }
            let mut complete = false;
            for ch in chars.by_ref().take(32) {
                if ('@'..='~').contains(&ch) {
                    complete = true;
                    break;
                }
            }
            if !complete {
                return None;
            }
        } else if ch == '\n' || ch == '\r' || !ch.is_control() {
            plain.push(ch);
        }
    }
    if !plain.lines().any(|line| line.trim() == CODEX_PAGE) {
        return None;
    }
    let (_, after) = plain.split_once("2. Enter this one-time code")?;
    let code = after
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())?
        .trim();
    // Require a complete line: chunk boundaries must not truncate an accepted code.
    if !after.contains(&format!("{code}\n")) && !after.contains(&format!("{code}\r\n")) {
        return None;
    }
    codex_code(code).then(|| Zeroizing::new(code.to_owned()))
}

/// The complete address of the page of Claude in `bytes`.
#[must_use]
pub fn claude(bytes: &[u8]) -> Option<Zeroizing<String>> {
    let start = bytes
        .windows(CLAUDE_PAGE.len())
        .position(|part| part == CLAUDE_PAGE.as_bytes())?;
    let remaining = &bytes[start..];
    // Both ordinary text and OSC 8 hyperlinks terminate before these bytes.
    let end = remaining
        .iter()
        .position(|byte| byte.is_ascii_whitespace() || *byte == 0x1b || *byte == 7)?;
    let raw = std::str::from_utf8(remaining.get(..end)?).ok()?;
    claude_page(raw).then(|| Zeroizing::new(raw.to_owned()))
}

/// Whether `raw` is the page of Claude for its own client, with one value for each field.
#[must_use]
pub fn claude_page(raw: &str) -> bool {
    if raw.len() > 2048 || !raw.bytes().all(|byte| byte.is_ascii_graphic()) {
        return false;
    }
    let Ok(url) = url::Url::parse(raw) else {
        return false;
    };
    if url.scheme() != "https"
        || url.host_str() != Some("claude.com")
        || url.path() != "/cai/oauth/authorize"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.fragment().is_some()
    {
        return false;
    }
    let mut query = BTreeMap::new();
    for (key, value) in url.query_pairs() {
        if query.insert(key, value).is_some() {
            return false;
        }
    }
    [
        ("client_id", "9d1c250a-e61b-44d9-88ed-5944d1962f5e"),
        ("response_type", "code"),
        (
            "redirect_uri",
            "https://platform.claude.com/oauth/code/callback",
        ),
        ("code_challenge_method", "S256"),
    ]
    .into_iter()
    .all(|(key, value)| query.get(key).is_some_and(|actual| actual == value))
        && ["state", "code_challenge"]
            .into_iter()
            .all(|key| query.get(key).is_some_and(|value| !value.is_empty()))
}

/// Whether `code` is a one-time code that a person enters on [`CODEX_PAGE`].
#[must_use]
pub fn codex_code(code: &str) -> bool {
    (4..=32).contains(&code.len())
        && code
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests;
