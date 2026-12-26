//! The rate of an encoder that runs: the `openh264` crate has no safe call for it.

use std::ffi::c_int;

use openh264::encoder::Encoder;
use openh264_sys2::{
    ENCODER_OPTION, ENCODER_OPTION_BITRATE, ENCODER_OPTION_MAX_BITRATE, SBitrateInfo,
    SPATIAL_LAYER_0,
};

use super::Error;

/// Sets the bits in each second of the one layer, with no new key frame. `encoder` must have encoded a frame:
/// before it the library refuses the call.
pub(super) fn apply(encoder: &mut Encoder, rate: u32) -> Result<(), Error> {
    let rate = c_int::try_from(rate).map_err(|_| Error::Encoder)?;
    // The library refuses a rate above its own limit, which starts as the first rate. Above the limit of each
    // level it takes the limit of the level of the stream.
    set(encoder, ENCODER_OPTION_MAX_BITRATE, c_int::MAX)?;
    set(encoder, ENCODER_OPTION_BITRATE, rate)
}

#[expect(
    unsafe_code,
    reason = "the rate of a running encoder is set only through the option call of the C library"
)]
fn set(encoder: &mut Encoder, option: ENCODER_OPTION, rate: c_int) -> Result<(), Error> {
    let mut wanted = SBitrateInfo {
        iLayer: SPATIAL_LAYER_0,
        iBitrate: rate,
    };
    // SAFETY: both options read one `SBitrateInfo` during the call and keep no pointer to it
    // (`welsEncoderExt.cpp`, `CWelsH264SVCEncoder::SetOption`), and `encoder` is borrowed alone.
    let refused = unsafe {
        encoder
            .raw_api()
            .set_option(option, (&raw mut wanted).cast())
    };
    if refused == 0 {
        Ok(())
    } else {
        Err(Error::Encoder)
    }
}
