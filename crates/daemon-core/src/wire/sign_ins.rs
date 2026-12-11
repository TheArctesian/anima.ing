//! The sign-ins of the agent programs of a node (K8 Section 14, TH205; R-770): the report of
//! their state in the push, and the one copy of a login file that a person asked for.
//!
//! Every body here comes from a device the hub does not trust, or goes to it: the checks are pure.
//! [`SignInBytes`] and [`SignInText`] hold a sign-in: they implement no `Debug`, `Display`,
//! `Clone`, `PartialEq` or `Serialize` that can print them, and wipe on drop (LOG-007).

mod copy;
mod report;

pub use copy::{
    MAX_SIGN_IN_BYTES, MAX_SIGN_IN_COPY, SignInBytes, SignInCopy, SignInCopyState, SignInRequest,
    SignInRequests, SignInRequestsPoll, SignInText, is_one_object,
};
pub use report::{
    MOST_SIGN_IN_PROGRAMS, SignInCopySwitch, SignInReport, SignInState, SignIns, SignInsReceipt,
    is_program_word,
};
