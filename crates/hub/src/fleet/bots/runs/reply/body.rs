//! The text of the reply of a run (THR-270): the final message of the agent, made safe to post as
//! one comment of the GitHub App of the hub. Pure.
//!
//! The message is the output of an agent that read text of GitHub, so it is hostile text: a
//! comment can tell the agent to write what a stranger wants posted. Before it leaves the hub:
//!
//! - each secret that the shared redaction knows is replaced (LOG-007, RED-001), also a token of
//!   GitHub that the run held;
//! - each control character but a tab and a line end goes, and each character that turns the
//!   direction of text, so nothing hides in it;
//! - a mention (`@name`, `@org/team`) gets a zero-width space after the `@`, so the App notifies
//!   nobody;
//! - an image (`![`) gets the same space after the `!`, so GitHub fetches no address of the
//!   message (an image address can carry data out);
//! - a tag of HTML (`<x`, `</`, `<!`, `<?`) gets the same space after the `<`, so no comment or
//!   tag hides text and no `<img>` loads;
//! - the text is cut to [`REPLY_MOST`] characters, with a line that says so.
//!
//! The space is put in everywhere, also in code: where a fence of code ends is a question of the
//! parser of GitHub, and a wrong guess would leave a mention live.

/// The most characters of the message that a reply keeps. At most two spaces go in for each three
/// characters (`<![`), so the body stays below the 65,536 characters of a K-E1 `Text`.
pub const REPLY_MOST: usize = 39_000;
/// The line that ends a reply that was cut.
const CUT: &str = "\n\n(Anima cut this reply: the full text is in the thread of the run.)";
/// The character that breaks a mention, an image or a tag.
const BREAK: char = '\u{200B}';
/// The largest number of an issue or a pull request that the hub sends (K-E1 `Number`).
const NUMBER_MOST: u64 = 1 << 53;

/// The number of the issue or pull request that the reference of a trigger names (`issue#3`,
/// `pull#12`); `None` for a reference of a run, a time or anything else.
#[must_use]
pub fn issue_number(reference: &str) -> Option<u64> {
    let digits = reference
        .strip_prefix("issue#")
        .or_else(|| reference.strip_prefix("pull#"))?;
    let plain =
        !digits.is_empty() && digits.len() <= 20 && digits.bytes().all(|b| b.is_ascii_digit());
    plain
        .then(|| digits.parse::<u64>().ok())
        .flatten()
        .filter(|number| (1..=NUMBER_MOST).contains(number))
}

/// The body of the reply to post for the final `message` of a run; `None` when nothing is left
/// to say.
#[must_use]
pub fn body(message: &str) -> Option<String> {
    let redacted = redaction::redact_document(message);
    let plain: String = redacted.chars().filter(|c| kept(*c)).collect();
    let trimmed = plain.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut cut: String = trimmed.chars().take(REPLY_MOST).collect();
    if cut.len() < trimmed.len() {
        cut.push_str(CUT);
    }
    Some(broken(&cut))
}

/// Whether `c` may stay in a reply: no control character but a tab and a line end, and no
/// character that turns the direction of text.
fn kept(c: char) -> bool {
    let turns =
        matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}');
    !turns && (!c.is_control() || matches!(c, '\t' | '\n' | '\r'))
}

/// `text` with [`BREAK`] after each `@` of a mention, each `!` of an image and each `<` of a tag.
fn broken(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        let next = chars.peek().copied();
        if next.is_some_and(|next| breaks(c, next)) {
            out.push(BREAK);
        }
    }
    out
}

/// Whether `c` followed by `next` starts a mention, an image or a tag.
fn breaks(c: char, next: char) -> bool {
    match c {
        '@' => next.is_ascii_alphanumeric(),
        '!' => next == '[',
        '<' => next.is_ascii_alphabetic() || matches!(next, '!' | '/' | '?'),
        _ => false,
    }
}
