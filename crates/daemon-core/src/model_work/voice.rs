//! The models of voice control (`contracts/compute/voice-models.md`): the switch at the machine, the policy that
//! stays in force while the hub is away, and the file that the voice program reads. Pure.

pub mod published;
pub mod standing;
pub mod switch;
#[cfg(test)]
mod tests;

/// What a voice model does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// A recording in, its words out, in a server of its own.
    Speech,
    /// A request and a list in, one letter out, on the managed router.
    Choice,
}

impl Job {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Speech => "speech",
            Self::Choice => "choice",
        }
    }
}
