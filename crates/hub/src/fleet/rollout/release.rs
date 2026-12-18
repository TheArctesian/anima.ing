//! The verified daemon releases that the hub keeps and gives to its machines (ROL-005 to ROL-011;
//! K8 Section 8.3). The bytes come from the release host and are checked with the public key in the
//! program (ROL-007) before the hub keeps them; the machine checks them again by itself (ROL-010).

mod fetch;
mod kept;
mod sending;
mod serving;
mod source;

#[cfg(test)]
pub(in crate::fleet::rollout) use fetch::Gathered;
pub use fetch::{FETCH_DEADLINE, FetchError, ReleaseHost, Wanted, fetch};
pub use kept::{Kept, MAX_SIGNATURE_BYTES, Shelf, target_text};
pub use sending::{
    Counted, FILE_TURN_WAIT, FileTurn, FileTurns, RATE_GRACE, SLOWEST_BYTES_PER_SECOND,
    start_sending, too_slow,
};
pub use serving::{program_file, record_answer, served};
pub use source::{PUBLIC_KEY, hub_release, public_key};
