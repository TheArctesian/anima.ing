//! The server's messages after sign-in (RFC 6143 Section 7.6), cut and checked against the limits.

use crate::screen::{Area, MAX_SIDE};

use super::Malformed;
use super::layout::{self, APPLE_DISPLAY_INFO, APPLE_LAYOUT, EXTENDED_SIZE, MAX_DISPLAYS, Monitor};

/// The bytes of one pixel as the gateway asks for it (`requests::pixel_format`).
pub(super) const PIXEL_BYTES: usize = 4;
/// A longer clipboard text is skipped, not an error: the operator may copy it for another purpose.
pub(super) const LONGEST_CUT_TEXT: usize = 1 << 20;
const RAW: i32 = 0;
const COPY_RECT: i32 = 1;
const ZLIB: i32 = 6;
const ZRLE: i32 = 16;
const DESKTOP_SIZE: i32 = -223;
/// The pointer's shape (RFC 6143 Section 7.8.1). A device that may send it does not draw its pointer
/// into the screen, where an old pointer stays until that part of the screen changes.
const CURSOR: i32 = -239;
/// The device may send each change without a request (rfbproto, "ContinuousUpdates"). A device that
/// can answers with [`Start::EndOfContinuousUpdates`].
const CONTINUOUS_UPDATES: i32 = -313;
/// The device may send fences (rfbproto, "Fence"); a device that sends without requests uses their
/// answers to send no faster than the gateway reads.
const FENCE: i32 = -312;
/// The encodings for the flow of updates. Apple's server is not asked for them.
pub(super) const FLOW: [i32; 2] = [CONTINUOUS_UPDATES, FENCE];
/// The longest payload of a fence (rfbproto, "Fence").
const LONGEST_FENCE: usize = 64;
/// The encodings the gateway asks for, most wanted first.
pub(super) const ENCODINGS: [i32; 7] = [
    ZRLE,
    ZLIB,
    COPY_RECT,
    RAW,
    EXTENDED_SIZE,
    DESKTOP_SIZE,
    CURSOR,
];

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Body<'a> {
    Raw(&'a [u8]),
    /// The pixels are on the screen already, at this corner.
    CopyFrom {
        x: usize,
        y: usize,
    },
    /// Raw pixels through the session's zlib stream.
    Zlib(&'a [u8]),
    /// ZRLE tiles through the session's ZRLE zlib stream.
    Zrle(&'a [u8]),
    /// No pixels: the screen now has the rectangle's width and height.
    NewSize,
    Layout(Vec<Monitor>),
    Ignored,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Rect<'a> {
    pub(super) area: Area,
    pub(super) body: Body<'a>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Start<'a> {
    /// An update of this many rectangles, which follow one by one ([`rect`]).
    Update {
        rects: usize,
    },
    Bell,
    /// The device's clipboard, in Latin-1.
    CutText(&'a [u8]),
    /// A clipboard text over the limit: the caller drops this many bytes that follow.
    LongCutText {
        skip: usize,
    },
    /// The device can send each change without a request, and now sends only after one.
    EndOfContinuousUpdates,
    /// A fence: its flags, and the payload that its answer carries back.
    Fence {
        flags: u32,
        payload: &'a [u8],
    },
}

enum Stop {
    Incomplete,
    Malformed(Malformed),
}

impl From<Malformed> for Stop {
    fn from(malformed: Malformed) -> Self {
        Self::Malformed(malformed)
    }
}

struct Unread<'a>(&'a [u8]);

impl<'a> Unread<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], Stop> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or(Stop::Incomplete)?;
        self.0 = rest;
        Ok(taken)
    }

    fn u16(&mut self) -> Result<usize, Stop> {
        let bytes = self.take(2)?;
        Ok(usize::from(u16::from_be_bytes([bytes[0], bytes[1]])))
    }

    fn u32(&mut self) -> Result<u32, Stop> {
        let bytes = self.take(4)?;
        Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }
}

fn whole<'a, T>(
    buffer: &'a [u8],
    read: impl FnOnce(&mut Unread<'a>) -> Result<T, Stop>,
) -> Result<Option<(T, usize)>, Malformed> {
    let mut unread = Unread(buffer);
    match read(&mut unread) {
        Ok(thing) => Ok(Some((thing, buffer.len() - unread.0.len()))),
        Err(Stop::Incomplete) => Ok(None),
        Err(Stop::Malformed(malformed)) => Err(malformed),
    }
}

/// The start of the message at the front of `buffer` and its length; an update is read by rectangle.
///
/// # Errors
/// [`Malformed`] when the bytes cannot be a message the gateway asked for.
pub(super) fn start(buffer: &[u8]) -> Result<Option<(Start<'_>, usize)>, Malformed> {
    whole(buffer, |unread| match unread.take(1)?[0] {
        0 => {
            unread.take(1)?;
            Ok(Start::Update {
                rects: unread.u16()?,
            })
        }
        2 => Ok(Start::Bell),
        3 => {
            unread.take(3)?;
            let length = usize::try_from(unread.u32()?).unwrap_or(usize::MAX);
            if length > LONGEST_CUT_TEXT {
                return Ok(Start::LongCutText { skip: length });
            }
            Ok(Start::CutText(unread.take(length)?))
        }
        150 => Ok(Start::EndOfContinuousUpdates),
        248 => {
            unread.take(3)?;
            let flags = unread.u32()?;
            let length = usize::from(unread.take(1)?[0]);
            if length > LONGEST_FENCE {
                return Err(Malformed::LongFence.into());
            }
            Ok(Start::Fence {
                flags,
                payload: unread.take(length)?,
            })
        }
        _ => Err(Malformed::UnknownMessage.into()),
    })
}

/// The rectangle at the front of `buffer` and its length; one outside `size` is refused at once.
///
/// # Errors
/// [`Malformed`], as [`start`].
pub(super) fn rect(
    buffer: &[u8],
    size: (usize, usize),
) -> Result<Option<(Rect<'_>, usize)>, Malformed> {
    whole(buffer, |unread| {
        let area = Area {
            x: unread.u16()?,
            y: unread.u16()?,
            width: unread.u16()?,
            height: unread.u16()?,
        };
        let encoding = unread.u32()?.cast_signed();
        if encoding == EXTENDED_SIZE || encoding == APPLE_LAYOUT {
            return layout_rect(unread, encoding, area);
        }
        if encoding == APPLE_DISPLAY_INFO {
            return apple_display_info(unread, area);
        }
        if encoding == DESKTOP_SIZE {
            if !(1..=MAX_SIDE).contains(&area.width) || !(1..=MAX_SIDE).contains(&area.height) {
                return Err(Malformed::BadSize.into());
            }
            return Ok(Rect {
                area,
                body: Body::NewSize,
            });
        }
        if encoding == CURSOR {
            return cursor_rect(unread, area, size);
        }
        if area.x + area.width > size.0 || area.y + area.height > size.1 {
            return Err(Malformed::OutsideScreen.into());
        }
        let body = pixel_body(unread, encoding, area.width * area.height)?;
        Ok(Rect { area, body })
    })
}

/// A pointer shape is read and dropped: the client draws its own pointer, as for an RDP device. Its
/// corner is the hot spot, not a place on the screen, so only its size is checked.
fn cursor_rect(
    unread: &mut Unread<'_>,
    area: Area,
    size: (usize, usize),
) -> Result<Rect<'static>, Stop> {
    if area.width > size.0 || area.height > size.1 {
        return Err(Malformed::LargePointer.into());
    }
    // The pixels, then a mask with one bit for each pixel and each row padded to a whole byte.
    unread.take(area.width * area.height * PIXEL_BYTES + area.width.div_ceil(8) * area.height)?;
    Ok(Rect {
        area,
        body: Body::Ignored,
    })
}

// Legacy Apple display records give dimensions without framebuffer origins.
fn apple_display_info(unread: &mut Unread<'_>, area: Area) -> Result<Rect<'static>, Stop> {
    unread.take(8)?;
    let count = unread.u16()?;
    if count > MAX_DISPLAYS {
        return Err(Malformed::TooManyBytes.into());
    }
    unread.take(28 * count)?;
    Ok(Rect {
        area: Area {
            width: 0,
            height: 0,
            ..area
        },
        body: Body::Ignored,
    })
}

fn layout_rect(unread: &mut Unread<'_>, encoding: i32, area: Area) -> Result<Rect<'static>, Stop> {
    let ignored = Rect {
        area: Area {
            width: 0,
            height: 0,
            ..area
        },
        body: Body::Ignored,
    };
    let (area, monitors) = if encoding == APPLE_LAYOUT {
        let length = unread.u16()?;
        if length > 20 + 56 * MAX_DISPLAYS {
            return Err(Malformed::TooManyBytes.into());
        }
        let Some(layout) = layout::apple(unread.take(length)?) else {
            return Ok(ignored);
        };
        layout
    } else {
        let count = usize::from(unread.take(4)?[0]);
        let records = unread.take(16 * count)?;
        if area.y != 0 || count > MAX_DISPLAYS {
            return Ok(ignored);
        }
        (area, layout::extended(records, area))
    };
    if !(1..=MAX_SIDE).contains(&area.width) || !(1..=MAX_SIDE).contains(&area.height) {
        return Err(Malformed::BadSize.into());
    }
    Ok(Rect {
        area,
        body: Body::Layout(monitors),
    })
}

fn pixel_body<'a>(unread: &mut Unread<'a>, encoding: i32, pixels: usize) -> Result<Body<'a>, Stop> {
    match encoding {
        RAW => Ok(Body::Raw(unread.take(pixels * PIXEL_BYTES)?)),
        COPY_RECT => Ok(Body::CopyFrom {
            x: unread.u16()?,
            y: unread.u16()?,
        }),
        ZLIB | ZRLE => {
            let length = usize::try_from(unread.u32()?).unwrap_or(usize::MAX);
            // zlib adds a few bytes to data it cannot shrink, never a multiple.
            if length > pixels * PIXEL_BYTES + 1024 {
                return Err(Malformed::TooManyBytes.into());
            }
            let packed = unread.take(length)?;
            Ok(if encoding == ZLIB {
                Body::Zlib(packed)
            } else {
                Body::Zrle(packed)
            })
        }
        _ => Err(Malformed::UnknownEncoding.into()),
    }
}
