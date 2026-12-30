//! Why a request did not finish: the codes and exit statuses of the command contract.
use serde::{Serialize, Serializer, ser::SerializeStruct as _};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Internal,
    BadRequest,
    Busy,
    TargetAway,
    KeyRefused,
    NoSpace,
    Incomplete,
    CheckFailed,
    NeedsPerson,
    Cancelled,
    ClockBehind,
    ClockNotSet,
}

impl Reason {
    /// The word of this reason in JSON.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::BadRequest => "bad_request",
            Self::Busy => "busy",
            Self::TargetAway => "target_away",
            Self::KeyRefused => "key_refused",
            Self::NoSpace => "no_space",
            Self::Incomplete => "incomplete",
            Self::CheckFailed => "check_failed",
            Self::NeedsPerson => "needs_person",
            Self::Cancelled => "cancelled",
            Self::ClockBehind => "clock_behind",
            Self::ClockNotSet => "clock_not_set",
        }
    }

    #[must_use]
    pub const fn exit_status(self) -> u8 {
        match self {
            Self::Internal => 1,
            Self::BadRequest => 2,
            Self::Busy => 3,
            Self::TargetAway => 4,
            Self::KeyRefused => 5,
            Self::NoSpace => 6,
            Self::Incomplete => 7,
            Self::CheckFailed => 8,
            Self::NeedsPerson => 9,
            Self::Cancelled => 10,
            Self::ClockBehind => 11,
            Self::ClockNotSet => 12,
        }
    }

    /// Whether the same request can succeed later with no change by a person.
    #[must_use]
    pub const fn retry(self) -> bool {
        matches!(self, Self::Busy | Self::TargetAway | Self::Incomplete)
    }

    /// Whether another try in the same night is useless or was refused by a person.
    pub(crate) const fn ends_the_turn(self) -> bool {
        matches!(
            self,
            Self::BadRequest | Self::KeyRefused | Self::NeedsPerson | Self::Cancelled
        )
    }

    /// The meaning of an exit status of restic, from its scripting page. An unknown status is a
    /// failure, as that page asks.
    pub(crate) const fn of_restic(status: Option<i32>) -> Self {
        match status {
            Some(3) => Self::Incomplete,
            Some(10) => Self::NeedsPerson,
            Some(11) => Self::Busy,
            Some(12) => Self::KeyRefused,
            Some(130) => Self::Cancelled,
            _ => Self::Internal,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct Failure {
    pub reason: Reason,
    message: &'static str,
}

impl Failure {
    pub(crate) const fn new(reason: Reason, message: &'static str) -> Self {
        Self { reason, message }
    }

    pub(crate) const fn refused(message: &'static str) -> Self {
        Self::new(Reason::BadRequest, message)
    }

    pub(crate) const fn internal(message: &'static str) -> Self {
        Self::new(Reason::Internal, message)
    }
}

impl From<Reason> for Failure {
    fn from(reason: Reason) -> Self {
        Self::new(
            reason,
            match reason {
                Reason::Internal => "The copy program failed.",
                Reason::BadRequest => "The request is not valid.",
                Reason::Busy => "Another job is using these copies.",
                Reason::TargetAway => "The backup place does not answer.",
                Reason::KeyRefused => "The key does not open these copies.",
                Reason::NoSpace => "There is not enough space.",
                Reason::Incomplete => "Some of the files could not be copied.",
                Reason::CheckFailed => "The copies did not pass the check.",
                Reason::NeedsPerson => "The expected copies are not at this place.",
                Reason::Cancelled => "The job was cancelled.",
                Reason::ClockBehind => "The clock of the server is behind its own records.",
                Reason::ClockNotSet => {
                    "The clock of the server is not set, so the age of the copies is not known."
                }
            },
        )
    }
}

impl Serialize for Failure {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("Failure", 3)?;
        fields.serialize_field("code", &self.reason)?;
        fields.serialize_field("message", self.message)?;
        fields.serialize_field("retry", &self.reason.retry())?;
        fields.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_restic_status_has_its_documented_meaning() {
        let expected = [
            (Some(1), Reason::Internal),
            (Some(2), Reason::Internal),
            (Some(3), Reason::Incomplete),
            (Some(10), Reason::NeedsPerson),
            (Some(11), Reason::Busy),
            (Some(12), Reason::KeyRefused),
            (Some(130), Reason::Cancelled),
            (Some(77), Reason::Internal),
            (None, Reason::Internal),
        ];
        for (status, reason) in expected {
            assert_eq!(
                Reason::of_restic(status),
                reason,
                "restic status {status:?}"
            );
        }
    }

    #[test]
    fn a_failure_is_written_as_the_contract_says() {
        let written = serde_json::to_value(Failure::from(Reason::TargetAway)).unwrap();
        assert_eq!(written["code"], "target_away");
        assert_eq!(written["retry"], true);
        assert_eq!(Reason::TargetAway.exit_status(), 4);
        assert_eq!(Reason::Cancelled.exit_status(), 10);
    }
}
