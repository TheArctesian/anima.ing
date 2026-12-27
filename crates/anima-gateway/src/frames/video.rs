//! The instructions of a picture as video (K4 Section 4, DRS-004): `video` once for each encoder, then for each frame
//! `blob` with its bytes and `areas`, which says what of the decoded picture is new.

use guac_protocol::Instruction;
use session_video::Frame;

use super::joining::over_both;
use super::{SCREEN_LAYER, blobs, instruction};
use crate::screen::Area;

/// Images use stream 0 and the clipboard stream 1.
const VIDEO_STREAM: &str = "2";
pub(crate) const MIMETYPE: &str = "video/vp8";
/// Four numbers each, with the opcode and the key: inside the 128 elements of one instruction.
const MOST_AREAS: usize = 30;

/// The parts that a frame of video draws: every pixel of `areas`, in few enough parts for one instruction.
pub(super) fn drawn_parts(areas: &[Area]) -> Vec<Area> {
    areas
        .chunks(areas.len().div_ceil(MOST_AREAS).max(1))
        .filter_map(|near| near.iter().copied().reduce(over_both))
        .collect()
}

/// A new stream: the client starts a new decoder. The next frame is a key frame.
pub(super) fn opening() -> Instruction {
    instruction("video", [VIDEO_STREAM, SCREEN_LAYER, MIMETYPE], &[])
}

/// One frame. The client decodes it and draws `parts` of it.
pub(super) fn drawing(video: &Frame, parts: &[Area]) -> Vec<Instruction> {
    let mut sent: Vec<_> = blobs(VIDEO_STREAM, &video.bytes).collect();
    let numbers: Vec<_> = parts
        .iter()
        .flat_map(|part| [part.x, part.y, part.width, part.height])
        .map(|number| number.to_string())
        .collect();
    let key = if video.key { "1" } else { "0" };
    sent.push(instruction("areas", [key], &numbers));
    sent
}
