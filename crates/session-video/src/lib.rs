//! The picture of a remote session as VP8, one frame for each picture (DRS-004). Pure: no I/O and no clock.
//!
//! No picture waits for a later one, so a decoder gives each at once.

mod planes;

use planes::Planes;
pub use vp8::Frame;

/// Each pixel of a screen is three bytes: red, green, blue.
pub const BYTES_PER_PIXEL: usize = 3;
/// The longest and the shorter side of a picture that the encoder takes.
const LONGEST_SIDE: usize = 3840;
const SHORTER_SIDE: usize = 2160;
/// The encoder works in blocks of 16 pixels and refuses a picture smaller than one.
const LEAST_SIDE: usize = 16;
/// The rate is divided over this many frames in each second, so one frame stays small at each rate.
pub const FRAMES_PER_SECOND: u32 = 30;
/// Below this the picture cannot be read.
pub const LEAST_RATE: u32 = 100_000;
/// Above this many bits for each pixel in each second the picture does not get better.
const MOST_RATE_OF_A_PIXEL: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("the encoder does not take a picture of this size")]
    Size,
    #[error("the pixels do not fill the screen, or the part is not inside it")]
    OutsideScreen,
    #[error("the video encoder failed")]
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

/// Encodes the screens of one size. A new size needs a new encoder, which starts with a key frame.
pub struct Encoder {
    stream: vp8::Encoder,
    size: (usize, usize),
    picture: Planes,
    /// The bits in each second that the caller wants, and those that the stream has.
    rate: u32,
    applied: u32,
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
        let picture = Planes::black(width, height);
        let stream = vp8::Encoder::new(picture.size(), FRAMES_PER_SECOND, kilobits(rate))
            .map_err(|_| Error::Encoder)?;
        Ok(Self {
            stream,
            size: (width, height),
            picture,
            rate,
            applied: rate,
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

    /// The frame of the picture as it is now.
    ///
    /// # Errors
    /// [`Error::Encoder`] when the encoder fails or gives no frame.
    pub fn encode(&mut self) -> Result<Frame, Error> {
        if self.applied != self.rate {
            self.stream
                .set_rate(kilobits(self.rate))
                .map_err(|_| Error::Encoder)?;
            self.applied = self.rate;
        }
        let frame = self
            .stream
            .encode(self.picture.coded())
            .map_err(|_| Error::Encoder)?;
        self.picture.settle();
        Ok(frame)
    }
}

fn usable(rate: u32, (width, height): (usize, usize)) -> u32 {
    let most = u32::try_from(width * height * MOST_RATE_OF_A_PIXEL).unwrap_or(u32::MAX);
    rate.clamp(LEAST_RATE, most.max(LEAST_RATE))
}

/// VP8 counts its rate in thousands of bits.
const fn kilobits(rate: u32) -> u32 {
    rate / 1_000
}
