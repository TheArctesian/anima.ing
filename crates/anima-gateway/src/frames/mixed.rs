//! The frames of a client that decodes video: a change goes as pictures while they fit the rate, and as video when
//! they do not (DRS-004). What stays still is then sent again as pictures (DRS-006).
//!
//! The caller gives the time, counted from the start of the session.

use std::time::Duration;

use guac_protocol::Instruction;
use session_video::{Encoder, Part, Pixels};

use super::{Formats, FrameError, Rate, Soft, bytes, frame, joining, picture, told, video};
use crate::screen::{Area, Changes, Screen};

/// A picture of a few words. A lower limit would send one line of text as video at a low rate.
const LEAST_SHARE: usize = 4096;

pub(crate) struct Mixed {
    soft: Soft,
    /// Boxed: it is large, and moves to the thread that encodes and back with each frame.
    encoder: Option<Box<Encoder>>,
    /// The pixels of the smallest change whose pictures did not fit: a change as large as that is not tried again
    /// until the whole screen is sharp, because each try costs the time of its pictures.
    too_much: Option<usize>,
}

/// What a frame shows, and how: at `now`, for a client with `formats` on a path of `rate`.
#[derive(Clone, Copy)]
pub(crate) struct Showing<'a> {
    pub(crate) screen: &'a Screen,
    pub(crate) formats: Formats,
    pub(crate) rate: &'a Rate,
    pub(crate) now: Duration,
}

pub(crate) enum Made {
    Frame(Vec<Instruction>),
    /// The access unit is missing.
    Started(Started),
}

/// A frame whose access unit is not made yet. It holds all that the work needs, so a different thread can do it.
pub(crate) struct Started {
    before: Vec<Instruction>,
    encoder: Box<Encoder>,
    parts: Vec<Area>,
    after: Vec<Instruction>,
}

/// A frame of video with the encoder that the next one needs.
pub(crate) struct Encoded {
    pub(crate) frame: Vec<Instruction>,
    encoder: Box<Encoder>,
}

impl Started {
    /// The slow part of a frame: some milliseconds of computing.
    pub(crate) fn encode(mut self) -> Result<Encoded, FrameError> {
        let unit = self.encoder.encode()?;
        let mut frame = self.before;
        frame.extend(video::drawing(&unit, &self.parts));
        frame.append(&mut self.after);
        Ok(Encoded {
            frame,
            encoder: self.encoder,
        })
    }
}

impl Mixed {
    pub(crate) fn new() -> Self {
        Self {
            soft: Soft::none(0, 0),
            encoder: None,
            too_much: None,
        }
    }

    /// When a part has been still for long enough to be sent as a picture; `None` when the client shows no video.
    pub(crate) fn due(&self) -> Option<Duration> {
        self.soft.due()
    }

    /// The encoder of a frame goes back for the next one, which continues its stream.
    pub(crate) fn take_back(&mut self, encoded: Encoded) -> Vec<Instruction> {
        self.encoder = Some(encoded.encoder);
        encoded.frame
    }

    /// The frame for `changes` of the screen, without its `sync`. An error leaves the client without them.
    pub(crate) fn make(
        &mut self,
        changes: &Changes,
        showing: Showing<'_>,
    ) -> Result<Made, FrameError> {
        let Showing {
            screen,
            formats,
            rate,
            now,
        } = showing;
        if changes.resized {
            self.soft = Soft::none(screen.width(), screen.height());
        }
        for moved in &changes.moved {
            self.soft.moved(moved, now);
        }
        if !formats.video || !session_video::takes(screen.width(), screen.height()) {
            let mut frame = frame(screen, changes, formats)?;
            frame.extend(self.sharpened(showing, usize::MAX)?);
            return Ok(Made::Frame(frame));
        }
        let share = rate.frame_bytes().max(LEAST_SHARE);
        let mut frame = told(screen, changes);
        let areas = joining::joined(&changes.areas);
        if let Some(pictures) = self.fitting(&areas, showing, share)? {
            frame.extend(pictures);
            // What moves goes first: a frame full of pictures of still parts holds the next change back.
            let most = if areas.is_empty() { share } else { share / 4 };
            let left = share.saturating_sub(bytes(&frame)).min(most);
            frame.extend(self.sharpened(showing, left)?);
            return Ok(Made::Frame(frame));
        }
        let parts = video::drawn_parts(&areas);
        for part in &parts {
            self.soft.drew(*part, now);
        }
        // The rest of the screen gets sharp also while a part of it never stops.
        let after = self.sharpened(showing, share / 4)?;
        let (encoder, opening) = self.encoder_of(showing)?;
        frame.extend(opening);
        Ok(Made::Started(Started {
            before: frame,
            encoder: drawn(encoder, screen, &parts)?,
            parts,
            after,
        }))
    }

    /// `areas` as pictures, or `None` when they take more than `share` bytes.
    fn fitting(
        &mut self,
        areas: &[Area],
        showing: Showing<'_>,
        share: usize,
    ) -> Result<Option<Vec<Instruction>>, FrameError> {
        if self.soft.due().is_none() {
            self.too_much = None;
        }
        let pixels = areas.iter().copied().map(joining::pixels).sum();
        if self.too_much.is_some_and(|too_much| pixels >= too_much) {
            return Ok(None);
        }
        let mut fitting = Vec::new();
        for &area in areas {
            fitting.extend(picture(showing.screen, area, showing.formats)?);
            if bytes(&fitting) > share {
                self.too_much = Some(pixels);
                return Ok(None);
            }
        }
        Ok(Some(fitting))
    }

    /// Pictures of the parts that are still, until they fill `share` bytes.
    fn sharpened(
        &mut self,
        showing: Showing<'_>,
        share: usize,
    ) -> Result<Vec<Instruction>, FrameError> {
        let mut sharpened = Vec::new();
        while bytes(&sharpened) < share {
            let Some(still) = self.soft.next_still(showing.now) else {
                break;
            };
            sharpened.extend(picture(showing.screen, still, showing.formats)?);
        }
        Ok(sharpened)
    }

    /// The encoder for a screen of this size and rate, and the instruction that tells the client that a new one starts
    /// its stream.
    fn encoder_of(
        &mut self,
        showing: Showing<'_>,
    ) -> Result<(Box<Encoder>, Option<Instruction>), FrameError> {
        let size = (showing.screen.width(), showing.screen.height());
        // Base64 writes three bytes as four.
        let rate = showing.rate.now() / 4 * 3;
        if let Some(mut encoder) = self.encoder.take().filter(|encoder| encoder.size() == size) {
            encoder.set_rate(rate);
            return Ok((encoder, None));
        }
        let encoder = Encoder::new(size.0, size.1, rate)?;
        Ok((Box::new(encoder), Some(video::opening())))
    }
}

/// `encoder` with `parts` of the screen in its picture.
fn drawn(
    mut encoder: Box<Encoder>,
    screen: &Screen,
    parts: &[Area],
) -> Result<Box<Encoder>, FrameError> {
    let pixels = Pixels::new(screen.width(), screen.height(), screen.rgb())?;
    for &Area {
        x,
        y,
        width,
        height,
    } in parts
    {
        let part = Part {
            x,
            y,
            width,
            height,
        };
        encoder.draw(pixels, part)?;
    }
    Ok(encoder)
}
