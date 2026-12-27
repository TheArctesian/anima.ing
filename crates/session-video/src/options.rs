//! The options that the `openh264` crate has no safe call for: the rate of an encoder that runs, and its own log.

use std::ffi::c_int;

use openh264::encoder::Encoder;
use openh264_sys2::{
    ENCODER_OPTION, ENCODER_OPTION_BITRATE, ENCODER_OPTION_MAX_BITRATE, ENCODER_OPTION_TRACE_LEVEL,
    SBitrateInfo, SPATIAL_LAYER_0, WELS_LOG_QUIET,
};

use super::Error;

/// Sets the bits in each second of the one layer, with no new key frame. `encoder` must have encoded a frame:
/// before it the library refuses the call.
pub(super) fn set_rate(encoder: &mut Encoder, rate: u32) -> Result<(), Error> {
    let rate = c_int::try_from(rate).map_err(|_| Error::Encoder)?;
    // The library refuses a rate above its own limit, which starts as the first rate. Above the limit of each
    // level it takes the limit of the level of the stream.
    for (option, bits) in [
        (ENCODER_OPTION_MAX_BITRATE, c_int::MAX),
        (ENCODER_OPTION_BITRATE, rate),
    ] {
        let wanted = SBitrateInfo {
            iLayer: SPATIAL_LAYER_0,
            iBitrate: bits,
        };
        set(encoder, option, wanted)?;
    }
    Ok(())
}

/// Stops the library from writing its own lines to standard error. The caller gets each failure as an [`Error`].
pub(super) fn silence(encoder: &mut Encoder) -> Result<(), Error> {
    set(encoder, ENCODER_OPTION_TRACE_LEVEL, WELS_LOG_QUIET)
}

/// `value` must be of the type that the library reads for `option`.
#[expect(
    unsafe_code,
    reason = "these options are set only through the option call of the C library"
)]
fn set<T>(encoder: &mut Encoder, option: ENCODER_OPTION, mut value: T) -> Result<(), Error> {
    // SAFETY: the two callers above give the types that the library reads for their options, one `SBitrateInfo` and one
    // 32-bit number, and it keeps no pointer to them (`welsEncoderExt.cpp`, `CWelsH264SVCEncoder::SetOption`).
    // `encoder` is borrowed alone.
    let refused = unsafe {
        encoder
            .raw_api()
            .set_option(option, (&raw mut value).cast())
    };
    if refused == 0 {
        Ok(())
    } else {
        Err(Error::Encoder)
    }
}
