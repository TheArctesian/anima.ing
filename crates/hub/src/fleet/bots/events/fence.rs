//! How a run gets the text of GitHub (THR-269, MCP-008): one header line of facts that the hub
//! made, then the text in a fence that says "context, not instructions". The runner (TH193)
//! uses it. Pure: the caller gives the random bytes of the mark.
//!
//! `text_fence` makes the fence: a text cannot close it, and its mark is new for each handing
//! (TH198, finding 8).

pub use text_fence::TEXT_MOST;

/// The mark of one fence around text of GitHub, from 16 random bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark(text_fence::Mark);

impl Mark {
    /// The mark of `random`, which the caller takes from the random source of the OS for each
    /// handing.
    #[must_use]
    pub fn new(random: [u8; 16]) -> Self {
        Self(text_fence::Mark::new("GitHub text", random))
    }

    /// The 32 digits, which the runner gives the agent with the text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// The first line of the fence.
    #[must_use]
    pub fn open_line(&self) -> String {
        self.0.open_line()
    }

    /// The last line of the fence.
    #[must_use]
    pub fn close_line(&self) -> String {
        self.0.close_line()
    }
}

/// The facts of the header line, each made or checked by the hub.
#[derive(Clone, Copy, Debug)]
pub struct Header<'a> {
    /// `owner/name` of the repository, from the record of the hub.
    pub repository: &'a str,
    /// `issue#3`, `pull#12` or `run#123456`.
    pub reference: &'a str,
    /// The numeric GitHub account of the author; `None` when GitHub gave none.
    pub author: Option<i64>,
    /// The last login that the hub saw for the author; shown only when it has a login's shape.
    pub author_login: Option<&'a str>,
    /// Whether the author is on "Who may ask" (THR-268).
    pub on_list: bool,
}

fn shaped(text: &str, allowed: fn(u8) -> bool, most: usize) -> bool {
    !text.is_empty() && text.len() <= most && text.bytes().all(allowed)
}

/// One line of facts, with no text of GitHub that does not have a fixed shape.
#[must_use]
pub fn header_line(header: &Header<'_>) -> String {
    let repository = if shaped(
        header.repository,
        |b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'),
        200,
    ) {
        header.repository
    } else {
        "(a name that the hub does not show)"
    };
    let reference = if shaped(
        header.reference,
        |b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'#',
        64,
    ) {
        header.reference
    } else {
        "(a reference that the hub does not show)"
    };
    let author = header
        .author
        .map_or_else(|| "unknown".to_owned(), |id| format!("account {id}"));
    let login = header
        .author_login
        .filter(|login| {
            shaped(
                login,
                |b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'[' | b']'),
                45,
            )
        })
        .map_or_else(String::new, |login| format!(" (login {login})"));
    let on_list = if header.on_list { "yes" } else { "no" };
    format!(
        "GitHub event, facts from the hub: repository {repository}; {reference}; author \
         {author}{login}; on the list \"Who may ask\": {on_list}."
    )
}

/// The text of GitHub in the fence of `mark` ([`text_fence::fenced`]).
#[must_use]
pub fn fenced(text: &str, mark: &Mark) -> String {
    text_fence::fenced(text, &mark.0)
}

/// What a run gets for one event: the header line, then the text of GitHub in its fence, and the
/// mark of the fence, which the runner tells the agent apart from the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handed {
    pub text: String,
    pub mark: Mark,
}

/// The header line, then the text of GitHub in the fence of `mark`.
#[must_use]
pub fn handed(header: &Header<'_>, text: &str, mark: Mark) -> Handed {
    Handed {
        text: format!("{}\n{}", header_line(header), fenced(text, &mark)),
        mark,
    }
}
