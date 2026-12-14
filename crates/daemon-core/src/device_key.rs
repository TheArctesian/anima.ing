//! The key of a device (K10 Section 15, K8 Section 12; R-186): its public part, the text that a
//! request signs, the `Anima-Signature` header and the check of a signature. The hub checks
//! with it and the daemon signs with it, so both read one form. No I/O and no clock: the caller
//! gives the time and the nonce. [`FileKey`] is the key of kind `file`; [`crate::tpm`] makes and
//! uses a key of kind `hardware` on Linux.

mod file;
mod header;
pub(crate) mod messages;
mod public;
mod text;

#[cfg(test)]
mod tests;

pub use file::FileKey;
pub use header::{HEADER, Header, NONCE_BYTES};
pub use public::{KeyId, PublicKey, SIGNATURE_BYTES, Signature};
pub use text::{Proof, Request, Subject};

/// How far the time of a signature may be from the clock of the hub (K10 Section 15.6).
pub const WINDOW_SECONDS: i64 = 120;

/// How long the hub keeps a pair of device and nonce (K10 Section 15.6).
pub const NONCE_SECONDS: i64 = 300;
