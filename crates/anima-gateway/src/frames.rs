//! One frame for the client, as Guacamole instructions (guacamole-server `src/libguac/protocol.c`). The session ends it
//! with a `sync`.
//!
//! A JPEG is not exact: the client keeps its slightly different pixels until that part changes, as guacd does.

mod joining;
pub(crate) mod mixed;
mod pacing;
mod palette;
mod picture;
mod preset;
mod rate;
mod soft;
mod video;

use base64::Engine as _;
use guac_protocol::Instruction;

use crate::screen::{Area, Changes, Moved, OutsideScreen, Screen};
pub use pacing::{Lag, Next, Pace, Pacing};
use picture::Picture;
pub use preset::Preset;
pub use rate::Rate;
pub use soft::Soft;
pub(crate) use video::MIMETYPE as VIDEO;

/// `GUAC_COMP_OVER`: draw over what the layer holds.
const OVER: &str = "14";
/// The default layer: the remote screen.
const SCREEN_LAYER: &str = "0";
/// One image ends before the next begins, so one stream index is enough, as in guacd.
const IMAGE_STREAM: &str = "0";
/// The image bytes in one `blob`, as guacd sends (`GUAC_PROTOCOL_BLOB_MAX_LENGTH`). In
/// base64 they are 8064 characters, inside the 8192 bytes of one instruction.
const BLOB_BYTES: usize = 6048;

/// Which image formats the client draws, from its `image` instruction; every client draws PNG.
/// The session's [`Preset`] sets the JPEG quality and may take JPEG and video away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Formats {
    pub jpeg: bool,
    pub jpeg_quality: u8,
    /// H.264, from the client's `video` instruction (DRS-004).
    pub video: bool,
}

/// Why a frame was not made.
#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    /// The changes are not from this screen.
    #[error(transparent)]
    OutsideScreen(#[from] OutsideScreen),
    #[error("the PNG encoder failed")]
    Png(#[from] png::EncodingError),
    #[error("the JPEG encoder failed")]
    Jpeg(#[from] jpeg_encoder::EncodingError),
    #[error(transparent)]
    Video(#[from] session_video::Error),
}

/// The instructions that bring a client from the screen it has to `screen`, given the
/// `changes` taken from that screen, as pictures only.
///
/// # Errors
/// [`FrameError`] when `changes` are not from `screen` or an image encoder fails.
pub fn frame(
    screen: &Screen,
    changes: &Changes,
    formats: Formats,
) -> Result<Vec<Instruction>, FrameError> {
    let mut frame = told(screen, changes);
    let areas = joining::joined(&changes.areas);
    for &area in &areas {
        frame.extend(picture(screen, area, formats)?);
    }
    Ok(frame)
}

/// The new size and the moves: what goes before the new pixels of a frame.
fn told(screen: &Screen, changes: &Changes) -> Vec<Instruction> {
    let mut told = Vec::new();
    if changes.resized {
        let size = [screen.width(), screen.height()].map(|side| side.to_string());
        told.push(instruction("size", [SCREEN_LAYER], &size));
    }
    told.extend(changes.moved.iter().map(copy));
    told
}

fn picture(screen: &Screen, area: Area, formats: Formats) -> Result<Vec<Instruction>, FrameError> {
    let mut rgb = Vec::with_capacity(joining::pixels(area) * crate::screen::BYTES_PER_PIXEL);
    for row in screen.rows(area)? {
        rgb.extend_from_slice(row);
    }
    Ok(draw(area, &Picture::of(&rgb, area, formats)?))
}

/// Ends a frame: the client sends the same `timestamp` back when it has drawn the frame.
pub(crate) fn sync(timestamp: u64) -> Instruction {
    Instruction::new("sync", [timestamp.to_string()])
}

/// About how many bytes the instructions take on the wire.
pub(crate) fn bytes(instructions: &[Instruction]) -> usize {
    let args = instructions
        .iter()
        .flat_map(|instruction| &instruction.args);
    args.map(|arg| arg.len() + 2).sum()
}

/// `lag` (K4 Section 4, RA-067): the round trip and the processing lag of [`Pacing::lag`], in whole
/// milliseconds. guacd sends no such instruction, and guacamole-common-js ignores it.
#[must_use]
pub fn lag(lag: Lag) -> Instruction {
    let ms = |time: std::time::Duration| time.as_millis().to_string();
    Instruction::new("lag", [ms(lag.round_trip), ms(lag.processing)])
}

/// `copy`: the client moves pixels it already shows.
fn copy(moved: &Moved) -> Instruction {
    let Moved { from, x, y, .. } = *moved;
    let source = [from.x, from.y, from.width, from.height].map(|value| value.to_string());
    let target = [
        OVER.to_owned(),
        SCREEN_LAYER.to_owned(),
        x.to_string(),
        y.to_string(),
    ];
    let args = [SCREEN_LAYER.to_owned()]
        .into_iter()
        .chain(source)
        .chain(target);
    Instruction::new("copy", args)
}

fn draw(area: Area, picture: &Picture) -> Vec<Instruction> {
    let [x, y] = [area.x, area.y].map(|at| at.to_string());
    match picture {
        Picture::OneColour(colour) => {
            let [width, height] = [area.width, area.height].map(|side| side.to_string());
            let [red, green, blue] = colour.map(|part| part.to_string());
            let opaque = "255".to_owned();
            vec![
                instruction("rect", [SCREEN_LAYER], &[x, y, width, height]),
                instruction("cfill", [OVER, SCREEN_LAYER], &[red, green, blue, opaque]),
            ]
        }
        Picture::Image { mimetype, bytes } => {
            let placed = [(*mimetype).to_owned(), x, y];
            let mut image = vec![instruction(
                "img",
                [IMAGE_STREAM, OVER, SCREEN_LAYER],
                &placed,
            )];
            image.extend(blobs(IMAGE_STREAM, bytes));
            image.push(instruction("end", [IMAGE_STREAM], &[]));
            image
        }
    }
}

fn blobs(stream: &'static str, bytes: &[u8]) -> impl Iterator<Item = Instruction> {
    bytes.chunks(BLOB_BYTES).map(move |chunk| {
        let text = base64::engine::general_purpose::STANDARD.encode(chunk);
        instruction("blob", [stream], &[text])
    })
}

fn instruction<const N: usize>(opcode: &str, fixed: [&str; N], values: &[String]) -> Instruction {
    let fixed = fixed.into_iter().map(str::to_owned);
    Instruction::new(opcode, fixed.chain(values.iter().cloned()))
}
