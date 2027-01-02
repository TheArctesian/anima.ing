//! The channel between the hub and its runner (K12, contracts/hub-runner.md; tasks TH215 and
//! TH216). Both programs use this crate; the runner does not depend on the hub.
//!
//! - [`frame`]: the length-prefixed frames, with the size checked before any byte is reserved.
//! - [`message`]: the messages of K12 Section 5, parsed as hostile input with the limit of each
//!   type.
//! - [`handshake`]: both sides of the proof, the hub's [`handshake::admit`] and the runner's
//!   [`handshake::prove`].
//! - [`proof`]: the runner token and the two HMAC proofs of K12 Section 4.2, compared in constant
//!   time.
//! - [`secret`]: the plain sign-in, the git token of a run and the codes of a sign-in: no `Debug`, `Clone` or
//!   `Serialize`, and wiped on drop (LOG-007).
//! - [`admission`]: whether a runner takes runs: its route out and its size (K12 Sections 2.4
//!   and 9).

pub mod admission;
pub mod frame;
pub mod handshake;
pub mod message;
pub mod proof;
pub mod secret;

/// The protocol of this text (K12 Section 11). The hub accepts a runner with the same one only.
pub const PROTOCOL: u32 = 4;
