//! The picture of a remote session as H.264, one access unit for each frame (DRS-004). Pure: no I/O and no clock.
//!
//! The stream is Baseline with no picture that waits for a later one, so a decoder gives each frame at once.

mod options;
mod planes;

use openh264::encoder::{
    BitRate, ColorPrimaries, Complexity, EncoderConfig, FrameRate, FrameType, IntraFramePeriod,
    MatrixCoefficients, QpRange, RateControlMode, TransferCharacteristics, UsageType, VuiConfig,
};
use openh264::{OpenH264API, Timestamp};
use planes::Planes;

/// Each pixel of a screen is three bytes: red, green, blue.
pub const BYTES_PER_PIXEL: usize = 3;
/// The longest and the shorter side of a picture that the encoder takes.
const LONGEST_SIDE: usize = 3840;
const SHORTER_SIDE: usize = 2160;
/// The encoder works in blocks of 16 pixels and refuses a picture smaller than one.
const LEAST_SIDE: usize = 16;
/// The rate is divided over this many frames in each second, so one frame stays small at each rate.
pub const FRAMES_PER_SECOND: u32 = 30;
/// Below this the picture cannot be read, and the encoder refuses less than one bit for each frame.
pub const LEAST_RATE: u32 = 100_000;
/// Above this many bits for each pixel in each second the picture does not get better, and a small picture would
/// go over the limit of its level.
const MOST_RATE_OF_A_PIXEL: usize = 8;
/// 0 is lossless and 51 is the coarsest. Finer than 12 costs bytes that the eye does not see.
const FINEST: u8 = 12;
const COARSEST: u8 = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("the encoder does not take a picture of this size")]
    Size,
    #[error("the pixels do not fill the screen, or the part is not inside it")]
    OutsideScreen,
    #[error("the H.264 encoder failed")]
    Encoder,
}

/// A whole screen, row by row.
#[derive(Clone, Copy, Debug)]
pub struct Pixels<'a> {
    width: usize,
    height: usize,
    rgb: &'a [u8],
}

impl<'a> Pixels<'a> {
    /// # Errors
    /// [`Error::OutsideScreen`] when `rgb` does not fill `width` by `height` pixels.
    pub fn new(width: usize, height: usize, rgb: &'a [u8]) -> Result<Self, Error> {
        let bytes = width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(BYTES_PER_PIXEL));
        if bytes != Some(rgb.len()) || rgb.is_empty() {
            return Err(Error::OutsideScreen);
        }
        Ok(Self { width, height, rgb })
    }

    /// The row `y`, or the last one below the screen.
    fn row(&self, y: usize) -> &'a [u8] {
        let bytes = self.width * BYTES_PER_PIXEL;
        &self.rgb[y.min(self.height - 1) * bytes..][..bytes]
    }
}

/// A rectangle of the screen, in pixels from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

/// One frame of the stream, in the Annex B form: each part starts with 00 00 00 01.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessUnit {
    pub bytes: Vec<u8>,
    /// It needs no frame before it. The first of each encoder is one.
    pub key: bool,
}

/// Encodes the screens of one size. A new size needs a new encoder, which starts with a key frame.
pub struct Encoder {
    stream: openh264::encoder::Encoder,
    size: (usize, usize),
    picture: Planes,
    /// The bits in each second that the caller wants, and those that the running encoder has.
    rate: u32,
    applied: Option<u32>,
    frames: u64,
}

/// Whether [`Encoder::new`] takes pictures of `width` by `height`.
#[must_use]
pub const fn takes(width: usize, height: usize) -> bool {
    let (longer, shorter) = if width > height {
        (width, height)
    } else {
        (height, width)
    };
    shorter >= LEAST_SIDE && shorter <= SHORTER_SIDE && longer <= LONGEST_SIDE
}

impl Encoder {
    /// An encoder of pictures of `width` by `height`, at `rate` bits in each second. The first picture is a key
    /// frame, and `rate` sets how coarse it is.
    ///
    /// # Errors
    /// [`Error::Size`] when [`takes`] says no, and [`Error::Encoder`] when the encoder does not start.
    pub fn new(width: usize, height: usize, rate: u32) -> Result<Self, Error> {
        if !takes(width, height) {
            return Err(Error::Size);
        }
        let rate = usable(rate, (width, height));
        let config = EncoderConfig::new()
            .usage_type(UsageType::CameraVideoRealTime)
            .complexity(Complexity::Low)
            .rate_control_mode(RateControlMode::Bitrate)
            .bitrate(BitRate::from_bps(rate))
            .max_frame_rate(FrameRate::from_hz(30.0))
            // A skipped frame would leave the client without the pixels that it was told of.
            .skip_frames(false)
            .qp(QpRange::new(FINEST, COARSEST))
            // Only the first frame is a key frame: the tunnel loses nothing, and a key frame is large.
            .intra_frame_period(IntraFramePeriod::from_num_frames(0))
            .scene_change_detect(false)
            .num_threads(1)
            .vui(colours());
        let mut stream =
            openh264::encoder::Encoder::with_api_config(OpenH264API::from_source(), config)
                .map_err(|_| Error::Encoder)?;
        options::silence(&mut stream)?;
        Ok(Self {
            stream,
            size: (width, height),
            picture: Planes::black(width, height),
            rate,
            applied: None,
            frames: 0,
        })
    }

    #[must_use]
    pub const fn size(&self) -> (usize, usize) {
        self.size
    }

    /// The rate of the next frames, in bits in each second.
    pub fn set_rate(&mut self, rate: u32) {
        self.rate = usable(rate, self.size);
    }

    /// Takes a part of the screen into the picture. What is not taken stays as it was, so it costs no bits.
    ///
    /// # Errors
    /// [`Error::OutsideScreen`] when `screen` is not of the encoder's size or `part` is not inside it.
    pub fn draw(&mut self, screen: Pixels<'_>, part: Part) -> Result<(), Error> {
        let inside = |at: usize, length: usize, side: usize| {
            at.checked_add(length).is_some_and(|end| end <= side)
        };
        if (screen.width, screen.height) != self.size
            || !inside(part.x, part.width, screen.width)
            || !inside(part.y, part.height, screen.height)
        {
            return Err(Error::OutsideScreen);
        }
        if part.width > 0 && part.height > 0 {
            self.picture.draw(screen, part);
        }
        Ok(())
    }

    /// The access unit of the picture as it is now.
    ///
    /// # Errors
    /// [`Error::Encoder`] when the encoder fails or gives no frame.
    pub fn encode(&mut self) -> Result<AccessUnit, Error> {
        self.apply_rate()?;
        let at = Timestamp::from_millis(self.frames * 1000 / u64::from(FRAMES_PER_SECOND));
        self.frames += 1;
        let coded = self
            .stream
            .encode_at(&self.picture, at)
            .map_err(|_| Error::Encoder)?;
        let key = matches!(coded.frame_type(), FrameType::IDR);
        let bytes = coded.to_vec();
        if bytes.is_empty() {
            return Err(Error::Encoder);
        }
        Ok(AccessUnit { bytes, key })
    }

    /// The encoder starts with its first frame, at the rate of [`Encoder::new`]; later it takes a new rate.
    fn apply_rate(&mut self) -> Result<(), Error> {
        if self.frames > 0 && self.applied != Some(self.rate) {
            options::set_rate(&mut self.stream, self.rate)?;
            self.applied = Some(self.rate);
        }
        Ok(())
    }
}

fn usable(rate: u32, (width, height): (usize, usize)) -> u32 {
    let most = u32::try_from(width * height * MOST_RATE_OF_A_PIXEL).unwrap_or(u32::MAX);
    rate.clamp(LEAST_RATE, most.max(LEAST_RATE))
}

/// What [`planes`] makes: the matrix of BT.709 on the colours of a computer screen.
const fn colours() -> VuiConfig {
    VuiConfig::bt709()
        .color_primaries(ColorPrimaries::Bt709)
        .transfer_characteristics(TransferCharacteristics::Srgb)
        .matrix_coefficients(MatrixCoefficients::Bt709)
        .full_range(false)
}
