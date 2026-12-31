//! The DNS providers that a person can connect, and why one did not do what was asked.

const MOST_WORDS: usize = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Provider {
    Cloudflare,
}

impl Provider {
    pub const ALL: [Self; 1] = [Self::Cloudflare];

    /// The key that is stored and that the hub API takes.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Cloudflare => "cloudflare",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Cloudflare => "Cloudflare",
        }
    }

    /// The page of the provider that makes a token, with the permissions filled in.
    pub const fn token_link(self) -> &'static str {
        match self {
            Self::Cloudflare => super::cloudflare::TOKEN_LINK,
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|provider| provider.key() == key)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(super) enum Fault {
    #[error(
        "The provider refused the token. It is not complete, it ended, or it lacks the permission for this."
    )]
    Token,
    #[error("The provider does not have it. It can be deleted there already.")]
    NotFound,
    #[error("The provider limits the requests of this account now. Try again in a few minutes.")]
    Limited,
    /// No answer, or one that says nothing certain. A write can have arrived.
    #[error("The provider does not answer correctly now. Try again in a few minutes.")]
    Unavailable,
    #[error("The account has more domains or records than Anima reads.")]
    TooMany,
    /// The provider's own words, cleaned.
    #[error("The provider refused it. {0}")]
    Refused(String),
}

/// The whole text with a space for each control character: the text comes from outside.
pub(super) fn visible(text: &str) -> String {
    (text.chars())
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// A short line of visible characters, for a name or for words.
pub(super) fn clean(text: &str) -> String {
    let short: String = visible(text).chars().take(MOST_WORDS).collect();
    short.split_whitespace().collect::<Vec<_>>().join(" ")
}
