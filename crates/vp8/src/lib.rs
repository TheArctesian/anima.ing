//! VP8 for the picture of a remote session (DRS-004), by libvpx. The folder `libvpx/` holds the VP8 part of
//! [`RELEASE`], with no file changed; `vendor.py` writes it.

#[cfg(feature = "decoder")]
mod decoder;
mod encoder;

#[cfg(feature = "decoder")]
pub use decoder::{Decoder, Plane, Shown};
pub use encoder::{Encoder, Frame, Picture, Size};

/// The release of libvpx in `libvpx/`.
pub const RELEASE: &str = "1.16.0";
/// The encoder codes a picture in blocks of this many pixels on each side.
pub const BLOCK: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("the encoder does not take a picture of this size or a rate like this")]
    Refused,
    #[error("the planes do not fill the picture")]
    Planes,
    #[error("VP8 failed")]
    Failed,
}
