use std::ffi::{c_int, c_uint};
use std::ptr::NonNull;
use std::slice;

use super::{BLOCK, Error};

/// The width and the height of a picture in pixels. The two are even.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub width: usize,
    pub height: usize,
}

impl Size {
    /// The number of blocks that cover a picture of this size, row by row.
    #[must_use]
    pub const fn blocks(self) -> usize {
        self.width.div_ceil(BLOCK) * self.height.div_ceil(BLOCK)
    }

    const fn is_even(self) -> bool {
        self.width.is_multiple_of(2) && self.height.is_multiple_of(2)
    }
}

/// A picture in I420: a byte of brightness for each pixel, and two of colour for each square of two by two.
#[derive(Clone, Copy, Debug)]
pub struct Picture<'a> {
    pub brightness: &'a [u8],
    pub blue_side: &'a [u8],
    pub red_side: &'a [u8],
    /// A byte for each block of [`BLOCK`] by [`BLOCK`] pixels. A block with 0 stays as the frame before has it, and
    /// the encoder does not look at its pixels.
    pub changed: &'a [u8],
}

/// One frame of the stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub bytes: Vec<u8>,
    /// It needs no frame before it. Only the first of each encoder is one.
    pub key: bool,
}

/// Encodes pictures of one size, and gives each frame from the call that its picture came with.
pub struct Encoder {
    raw: NonNull<raw::Encoder>,
    size: Size,
}

// SAFETY: one thread at a time has the encoder (each call takes `&mut self`), and libvpx keeps nothing for a thread.
#[expect(
    unsafe_code,
    reason = "a pointer is not Send, and this one belongs to its Encoder alone"
)]
unsafe impl Send for Encoder {}

impl Encoder {
    /// An encoder for `rate` kilobits in each second, divided over `frames_per_second`.
    ///
    /// # Errors
    /// [`Error::Refused`] when a side is odd, or when libvpx does not take the size or the rate.
    pub fn new(size: Size, frames_per_second: u32, rate: u32) -> Result<Self, Error> {
        let (Ok(width), Ok(height), true) = (
            c_uint::try_from(size.width),
            c_uint::try_from(size.height),
            size.is_even() && frames_per_second <= c_int::MAX.unsigned_abs(),
        ) else {
            return Err(Error::Refused);
        };
        #[expect(unsafe_code, reason = "libvpx is a C library")]
        // SAFETY: the call takes numbers and gives null or an encoder that `drop` gives back.
        let raw = unsafe { raw::anima_vp8_encoder_new(width, height, frames_per_second, rate) };
        NonNull::new(raw)
            .map(|raw| Self { raw, size })
            .ok_or(Error::Refused)
    }

    /// The rate of the next frames, in kilobits in each second.
    ///
    /// # Errors
    /// [`Error::Refused`] when libvpx does not take it.
    pub fn set_rate(&mut self, rate: u32) -> Result<(), Error> {
        #[expect(unsafe_code, reason = "libvpx is a C library")]
        // SAFETY: `raw` is an encoder until `drop`.
        let refused = unsafe { raw::anima_vp8_encoder_set_rate(self.raw.as_ptr(), rate) };
        if refused == 0 {
            Ok(())
        } else {
            Err(Error::Refused)
        }
    }

    /// The frame of `picture`.
    ///
    /// # Errors
    /// [`Error::Planes`] when a part of `picture` is not of the encoder's size, [`Error::Failed`] when libvpx fails.
    pub fn encode(&mut self, picture: Picture<'_>) -> Result<Frame, Error> {
        let pixels = self.size.width * self.size.height;
        if picture.brightness.len() != pixels
            || picture.blue_side.len() != pixels / 4
            || picture.red_side.len() != pixels / 4
            || picture.changed.len() != self.size.blocks()
        {
            return Err(Error::Planes);
        }
        let given = raw::Picture {
            brightness: picture.brightness.as_ptr(),
            blue_side: picture.blue_side.as_ptr(),
            red_side: picture.red_side.as_ptr(),
            changed: picture.changed.as_ptr(),
        };
        let mut made = raw::Frame {
            bytes: std::ptr::null(),
            length: 0,
            key: 0,
        };
        #[expect(unsafe_code, reason = "libvpx is a C library")]
        // SAFETY: `raw` is an encoder until `drop`, and the four parts have the lengths that its size needs.
        let failed = unsafe {
            raw::anima_vp8_encoder_encode(self.raw.as_ptr(), &raw const given, &raw mut made)
        };
        if failed != 0 || made.bytes.is_null() || made.length == 0 {
            return Err(Error::Failed);
        }
        #[expect(unsafe_code, reason = "libvpx is a C library")]
        // SAFETY: the bytes stay until the next call on this encoder, and they are copied before it.
        let bytes = unsafe { slice::from_raw_parts(made.bytes, made.length) }.to_vec();
        Ok(Frame {
            bytes,
            key: made.key != 0,
        })
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        #[expect(unsafe_code, reason = "libvpx is a C library")]
        // SAFETY: `raw` came from `anima_vp8_encoder_new`, and nothing uses it after this.
        unsafe {
            raw::anima_vp8_encoder_free(self.raw.as_ptr());
        }
    }
}

/// `shim.c`, with the same order of fields.
mod raw {
    use std::ffi::{c_int, c_uint};

    #[repr(C)]
    pub(super) struct Encoder {
        _private: [u8; 0],
    }

    #[repr(C)]
    pub(super) struct Picture {
        pub(super) brightness: *const u8,
        pub(super) blue_side: *const u8,
        pub(super) red_side: *const u8,
        pub(super) changed: *const u8,
    }

    #[repr(C)]
    pub(super) struct Frame {
        pub(super) bytes: *const u8,
        pub(super) length: usize,
        pub(super) key: c_int,
    }

    #[expect(unsafe_code, reason = "libvpx is a C library")]
    unsafe extern "C" {
        pub(super) fn anima_vp8_encoder_new(
            width: c_uint,
            height: c_uint,
            frames_per_second: c_uint,
            kilobits: c_uint,
        ) -> *mut Encoder;
        pub(super) fn anima_vp8_encoder_set_rate(encoder: *mut Encoder, kilobits: c_uint) -> c_int;
        pub(super) fn anima_vp8_encoder_encode(
            encoder: *mut Encoder,
            picture: *const Picture,
            made: *mut Frame,
        ) -> c_int;
        pub(super) fn anima_vp8_encoder_free(encoder: *mut Encoder);
    }
}
