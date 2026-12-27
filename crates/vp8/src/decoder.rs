use std::ffi::c_uint;
use std::ptr::NonNull;
use std::slice;

use super::Error;

/// One plane of a decoded picture: its rows, each `stride` bytes after the one before.
#[derive(Clone, Copy, Debug)]
pub struct Plane<'a> {
    pub bytes: &'a [u8],
    pub stride: usize,
}

/// A decoded picture: brightness, the blue side and the red side of its colours.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    pub width: usize,
    pub height: usize,
    pub planes: [Plane<'a>; 3],
}

/// Decodes one stream.
pub struct Decoder(NonNull<raw::Decoder>);

// SAFETY: one thread at a time has the decoder (each call takes `&mut self`), and libvpx keeps nothing for a thread.
#[expect(
    unsafe_code,
    reason = "a pointer is not Send, and this one belongs to its Decoder alone"
)]
unsafe impl Send for Decoder {}

impl Decoder {
    /// # Errors
    /// [`Error::Failed`] when the decoder does not start.
    pub fn new() -> Result<Self, Error> {
        #[expect(unsafe_code, reason = "libvpx is a C library")]
        // SAFETY: the call gives null or a decoder that `drop` gives back.
        let raw = unsafe { raw::anima_vp8_decoder_new() };
        NonNull::new(raw).map(Self).ok_or(Error::Failed)
    }

    /// The picture of `frame`, which is the next of its stream.
    ///
    /// # Errors
    /// [`Error::Failed`] when `frame` does not decode, or gives no picture at once.
    pub fn decode(&mut self, frame: &[u8]) -> Result<Shown<'_>, Error> {
        let length = c_uint::try_from(frame.len()).map_err(|_| Error::Failed)?;
        let mut shown = raw::Shown {
            planes: [std::ptr::null(); 3],
            strides: [0; 3],
            width: 0,
            height: 0,
        };
        #[expect(unsafe_code, reason = "libvpx is a C library")]
        // SAFETY: the decoder lives until `drop`, and `frame` has `length` bytes.
        let failed = unsafe {
            raw::anima_vp8_decoder_decode(self.0.as_ptr(), frame.as_ptr(), length, &raw mut shown)
        };
        if failed != 0 || shown.planes.iter().any(|plane| plane.is_null()) {
            return Err(Error::Failed);
        }
        let colour_rows = shown.height.div_ceil(2);
        let rows = [shown.height, colour_rows, colour_rows];
        Ok(Shown {
            width: shown.width,
            height: shown.height,
            planes: std::array::from_fn(|plane| {
                let stride = shown.strides[plane];
                #[expect(unsafe_code, reason = "libvpx is a C library")]
                // SAFETY: a plane of libvpx has `stride` bytes for each of its rows, and it stays until the next
                // call, which needs the decoder that this picture borrows.
                let bytes =
                    unsafe { slice::from_raw_parts(shown.planes[plane], stride * rows[plane]) };
                Plane { bytes, stride }
            }),
        })
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        #[expect(unsafe_code, reason = "libvpx is a C library")]
        // SAFETY: the pointer came from `anima_vp8_decoder_new`, and nothing uses it after this.
        unsafe {
            raw::anima_vp8_decoder_free(self.0.as_ptr());
        }
    }
}

/// `shim.c`, with the same order of fields.
mod raw {
    use std::ffi::{c_int, c_uint};

    #[repr(C)]
    pub(super) struct Decoder {
        _private: [u8; 0],
    }

    #[repr(C)]
    pub(super) struct Shown {
        pub(super) planes: [*const u8; 3],
        pub(super) strides: [usize; 3],
        pub(super) width: usize,
        pub(super) height: usize,
    }

    #[expect(unsafe_code, reason = "libvpx is a C library")]
    unsafe extern "C" {
        pub(super) fn anima_vp8_decoder_new() -> *mut Decoder;
        pub(super) fn anima_vp8_decoder_decode(
            decoder: *mut Decoder,
            bytes: *const u8,
            length: c_uint,
            shown: *mut Shown,
        ) -> c_int;
        pub(super) fn anima_vp8_decoder_free(decoder: *mut Decoder);
    }
}
