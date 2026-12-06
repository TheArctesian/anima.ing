//! Apple's system AVC encoder for bounded, already-authorized device PNG frames.

#![cfg(target_os = "macos")]

mod native;

pub use native::{EncodeError, Encoder, Frame};

#[cfg(test)]
mod tests;
