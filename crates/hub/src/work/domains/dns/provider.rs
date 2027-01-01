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

/// Characters that show nothing or turn the direction of the text, so that a line can look like a
/// different one.
const fn hidden(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}')
}

/// The whole text with a space for each control or hidden character: the text comes from outside.
pub(super) fn visible(text: &str) -> String {
    (text.chars())
        .map(|c| if c.is_control() || hidden(c) { ' ' } else { c })
        .collect()
}

/// A short line of visible characters, for a name or for words.
pub(super) fn clean(text: &str) -> String {
    let short: String = visible(text).chars().take(MOST_WORDS).collect();
    short.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::{clean, visible};

    #[test]
    fn host_076_words_of_the_provider_cannot_hide_or_turn_a_part_of_a_line() {
        let turned = "example.com\u{202e}moc.live\u{200b}\n";
        assert_eq!(visible(turned), "example.com moc.live  ");
        assert_eq!(clean("\u{feff}Home\u{2066}\u{3164} of\tÅsa"), "Home of Åsa");
    }
}
