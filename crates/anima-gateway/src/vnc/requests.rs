//! The client's messages (RFC 6143 Section 7.5), as bytes to send to the device.

use super::layout::{APPLE_DISPLAY_INFO, APPLE_LAYOUT};
use super::messages::{ENCODINGS, FLOW};

/// Guacamole's `key` and `mouse` carry X11 keysyms and button masks, so input passes as is.
#[must_use]
pub fn key(keysym: u32, pressed: bool) -> Vec<u8> {
    let mut message = vec![4, u8::from(pressed), 0, 0];
    message.extend_from_slice(&keysym.to_be_bytes());
    message
}

#[must_use]
pub fn pointer(buttons: u8, x: u16, y: u16) -> Vec<u8> {
    let mut message = vec![5, buttons];
    message.extend_from_slice(&x.to_be_bytes());
    message.extend_from_slice(&y.to_be_bytes());
    message
}

/// Little-endian true colour, red at bit 16: a pixel arrives as blue, green, red, unused.
pub(super) fn pixel_format() -> Vec<u8> {
    let mut message = vec![0, 0, 0, 0];
    message.extend_from_slice(&[32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0]);
    message
}

pub(super) fn encodings(apple_server: bool) -> Vec<u8> {
    // Apple sends monitor bounds only when both display encodings are advertised.
    let apple: &[i32] = if apple_server {
        &[APPLE_DISPLAY_INFO, APPLE_LAYOUT]
    } else {
        &FLOW
    };
    let count = u8::try_from(ENCODINGS.len() + apple.len()).unwrap_or_default();
    let mut message = vec![2, 0, 0, count];
    for encoding in ENCODINGS.iter().chain(apple) {
        message.extend_from_slice(&encoding.to_be_bytes());
    }
    message
}

/// Asks for the screen: all of it, or what changed since the last update.
#[must_use]
pub fn update(incremental: bool, width: u16, height: u16) -> Vec<u8> {
    let mut message = vec![3, u8::from(incremental), 0, 0, 0, 0];
    message.extend_from_slice(&width.to_be_bytes());
    message.extend_from_slice(&height.to_be_bytes());
    message
}

/// Asks the device to send each change inside the screen without a request (rfbproto,
/// "EnableContinuousUpdates"). The last of these messages names the area.
#[must_use]
pub fn continuous_updates(width: u16, height: u16) -> Vec<u8> {
    let mut message = vec![150, 1, 0, 0, 0, 0];
    message.extend_from_slice(&width.to_be_bytes());
    message.extend_from_slice(&height.to_be_bytes());
    message
}

/// The answer to a fence that asks for one (rfbproto, "Fence"); none for an answer. The gateway
/// reads each message whole and in order, so it keeps the three flags of order and clears the rest.
pub(super) fn fence_answer(flags: u32, payload: &[u8]) -> Option<Vec<u8>> {
    const REQUEST: u32 = 1 << 31;
    const BLOCK_BEFORE_BLOCK_AFTER_SYNC_NEXT: u32 = 0b111;
    if flags & REQUEST == 0 {
        return None;
    }
    let mut message = vec![248, 0, 0, 0];
    message.extend_from_slice(&(flags & BLOCK_BEFORE_BLOCK_AFTER_SYNC_NEXT).to_be_bytes());
    message.push(u8::try_from(payload.len()).ok()?);
    message.extend_from_slice(payload);
    Some(message)
}

/// The protocol carries Latin-1: a character outside it goes as a question mark.
#[must_use]
pub fn cut_text(text: &str) -> Vec<u8> {
    let latin1: Vec<u8> = text
        .chars()
        .map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?'))
        .collect();
    let mut message = vec![6, 0, 0, 0];
    message.extend_from_slice(
        &u32::try_from(latin1.len())
            .unwrap_or(u32::MAX)
            .to_be_bytes(),
    );
    message.extend_from_slice(&latin1);
    message
}
