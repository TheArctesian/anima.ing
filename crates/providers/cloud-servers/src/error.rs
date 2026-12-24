//! Why a provider did not do what was asked, with a sentence that a person can act on.

const MOST_CHARS: usize = 300;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProviderError {
    #[error("The provider refused the credentials. Check that they are complete and not deleted.")]
    SignIn,
    #[error("The credentials are not allowed to do that. {0}")]
    NotAllowed(String),
    #[error("The provider does not have it. It can be deleted there already.")]
    NotFound,
    #[error("The provider is busy with a different change of it. Try again in a minute.")]
    Busy,
    #[error("The provider limits the requests of this account now. Try again in a few minutes.")]
    Limited,
    /// No answer, or a fault of the provider. A change can have been made.
    #[error("The provider does not answer correctly now. Try again in a few minutes.")]
    Unavailable,
    /// The provider's own words, cleaned.
    #[error("The provider refused it. {0}")]
    Refused(String),
    #[error("The provider answered with something that Anima does not understand.")]
    Unexpected,
}

impl ProviderError {
    /// Whether the same question can get a different answer later.
    #[must_use]
    pub const fn passes(&self) -> bool {
        matches!(self, Self::Busy | Self::Limited | Self::Unavailable)
    }

    /// The error for an answer that is not a success, with what the provider `said`.
    #[must_use]
    pub(crate) fn of(status: u16, said: Option<&str>) -> Self {
        let words = said.map_or_default(clean);
        match status {
            401 => Self::SignIn,
            403 => Self::NotAllowed(words),
            404 | 410 => Self::NotFound,
            409 | 423 if words.is_empty() => Self::Busy,
            429 => Self::Limited,
            500.. => Self::Unavailable,
            _ => Self::Refused(words),
        }
    }
}

/// One line of visible characters: the text comes from outside.
pub fn clean(text: &str) -> String {
    let visible = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MOST_CHARS)
        .collect::<String>();
    visible.split_whitespace().collect::<Vec<_>>().join(" ")
}
