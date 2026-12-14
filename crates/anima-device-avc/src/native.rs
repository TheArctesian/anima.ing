#![expect(
    unsafe_code,
    reason = "the owned VideoToolbox encoder and bounded output cross the native C ABI"
)]

use std::ffi::c_void;
use std::ptr::NonNull;

const MAX_EDGE: u16 = 1280;
const MAX_PNG_BYTES: usize = 8 * 1024 * 1024;
const MAX_PICTURE: usize = 4 * 1024 * 1024 - 5;
const MAX_CONFIGURATION: usize = 16 * 1024;

#[repr(C)]
struct Output {
    configuration: *const u8,
    configuration_len: usize,
    picture: *const u8,
    picture_len: usize,
    key: bool,
}

unsafe extern "C" {
    fn anima_avc_open(width: u16, height: u16) -> *mut c_void;
    fn anima_avc_encode(
        encoder: *mut c_void,
        png: *const u8,
        png_len: usize,
        force_key: bool,
    ) -> Output;
    fn anima_avc_close(encoder: *mut c_void);
}

/// One complete AVC picture and the configuration needed to decode a new keyframe.
#[derive(Debug)]
pub struct Frame {
    pub configuration: Option<Vec<u8>>,
    pub picture: Vec<u8>,
    pub key: bool,
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum EncodeError {
    #[error("the device PNG dimensions or size exceed the AVC encoder bounds")]
    Image,
    #[error("the macOS AVC encoder could not start")]
    Unavailable,
    #[error("the macOS AVC encoder did not return a complete picture")]
    Incomplete,
}

/// Stateful encoder. Own on one blocking worker while the observation is live.
pub struct Encoder {
    native: NonNull<c_void>,
    dimensions: (u16, u16),
}

impl Encoder {
    /// Start an encoder for a PNG of the given nominal dimensions.
    ///
    /// # Errors
    /// Refuses empty or oversize dimensions, or an unavailable system encoder.
    pub fn new(width: u16, height: u16) -> Result<Self, EncodeError> {
        if width == 0 || height == 0 || width > MAX_EDGE || height > MAX_EDGE {
            return Err(EncodeError::Image);
        }
        // H.264 4:2:0 output uses even dimensions.
        let dimensions = (width.next_multiple_of(2), height.next_multiple_of(2));
        // SAFETY: the two bounded integer arguments require no borrowed storage.
        let native = NonNull::new(unsafe { anima_avc_open(width, height) })
            .ok_or(EncodeError::Unavailable)?;
        Ok(Self { native, dimensions })
    }

    #[must_use]
    pub fn dimensions(&self) -> (u16, u16) {
        self.dimensions
    }

    /// Encode one bounded PNG and synchronously collect its AVC picture.
    ///
    /// # Errors
    /// Refuses malformed or oversized input and incomplete or unbounded output.
    pub fn encode_png(&mut self, png: &[u8], force_key_frame: bool) -> Result<Frame, EncodeError> {
        if png.len() > MAX_PNG_BYTES || !png.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(EncodeError::Image);
        }
        // SAFETY: the buffer is readable for png.len(); the native pointer is exclusively owned.
        // Native output remains valid until the next call or close and is copied before returning.
        let output = unsafe {
            anima_avc_encode(
                self.native.as_ptr(),
                png.as_ptr(),
                png.len(),
                force_key_frame,
            )
        };
        if (force_key_frame && !output.key)
            || output.picture.is_null()
            || !(1..=MAX_PICTURE).contains(&output.picture_len)
        {
            return Err(EncodeError::Incomplete);
        }
        let configuration = if output.key {
            if output.configuration.is_null()
                || !(1..=MAX_CONFIGURATION).contains(&output.configuration_len)
            {
                return Err(EncodeError::Incomplete);
            }
            // SAFETY: checked size of the native encoder's owned configuration buffer.
            Some(unsafe {
                std::slice::from_raw_parts(output.configuration, output.configuration_len).to_vec()
            })
        } else {
            None
        };
        // SAFETY: checked size of the native encoder's owned picture buffer.
        let picture =
            unsafe { std::slice::from_raw_parts(output.picture, output.picture_len).to_vec() };
        Ok(Frame {
            configuration,
            picture,
            key: output.key,
        })
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: native is the uniquely owned encoder and this releases it exactly once.
        unsafe { anima_avc_close(self.native.as_ptr()) };
    }
}
