//! Bounded serve-sim AVCC framing for the device screen (THR-178).
//! One complete envelope occupies one binary message on the device screen transport.

const LENGTH_BYTES: usize = 4;
const MAX_CONFIG_BYTES: usize = 16 * 1024;
const MAX_UNITS: usize = 256;

/// Maximum binary WebSocket message, including the four-byte length and the tag.
pub const MAX_MESSAGE_BYTES: usize = 4 * 1024 * 1024;
const HEADER_BYTES: usize = LENGTH_BYTES + 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Packet<'a> {
    Configuration(&'a [u8]),
    KeyFrame(&'a [u8]),
    DeltaFrame(&'a [u8]),
    SeedJpeg(&'a [u8]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Refused {
    #[error("the device screen packet has an invalid length")]
    Length,
    #[error("the device screen packet has an unknown type")]
    Tag,
    #[error("the device screen packet has an invalid payload")]
    Payload,
}

impl<'a> Packet<'a> {
    /// Validate the envelope without copying the frame or allocating from a peer-provided size.
    ///
    /// # Errors
    ///
    /// Returns the refusal reason for an oversized, malformed or unsupported packet.
    pub fn decode(bytes: &'a [u8]) -> Result<Self, Refused> {
        if bytes.len() > MAX_MESSAGE_BYTES {
            return Err(Refused::Length);
        }
        let [a, b, c, d, tag, payload @ ..] = bytes else {
            return Err(Refused::Length);
        };
        let announced =
            usize::try_from(u32::from_be_bytes([*a, *b, *c, *d])).map_err(|_| Refused::Length)?;
        if announced != bytes.len() - LENGTH_BYTES {
            return Err(Refused::Length);
        }
        match tag {
            1 => configuration(payload),
            2 if frame_type(payload)? == Frame::Key => Ok(Self::KeyFrame(payload)),
            3 if frame_type(payload)? == Frame::Delta => Ok(Self::DeltaFrame(payload)),
            4 if payload.starts_with(&[0xff, 0xd8]) && payload.ends_with(&[0xff, 0xd9]) => {
                Ok(Self::SeedJpeg(payload))
            }
            2..=4 => Err(Refused::Payload),
            _ => Err(Refused::Tag),
        }
    }

    /// The maximum size of the frame body. The receiver applies the same message limit.
    pub const MAX_PAYLOAD: usize = MAX_MESSAGE_BYTES - HEADER_BYTES;
}

fn configuration(payload: &[u8]) -> Result<Packet<'_>, Refused> {
    if payload.len() <= MAX_CONFIG_BYTES
        && let [1, _, _, _, width, _, _, ..] = payload
        && width & 0b11 == 0b11
    {
        // The native decoder remains responsible for the AVC parameter-set syntax.
        return Ok(Packet::Configuration(payload));
    }
    Err(Refused::Payload)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Frame {
    Key,
    Delta,
}

fn frame_type(mut bytes: &[u8]) -> Result<Frame, Refused> {
    let mut frame = None;
    for _ in 0..MAX_UNITS {
        if bytes.is_empty() {
            return frame.ok_or(Refused::Payload);
        }
        let [a, b, c, d, payload @ ..] = bytes else {
            return Err(Refused::Payload);
        };
        let length =
            usize::try_from(u32::from_be_bytes([*a, *b, *c, *d])).map_err(|_| Refused::Payload)?;
        let (nal, rest) = payload.split_at_checked(length).ok_or(Refused::Payload)?;
        let header = nal.first().ok_or(Refused::Payload)?;
        if header & 0x80 != 0 {
            return Err(Refused::Payload);
        }
        let kind = match header & 0x1f {
            1..=4 => Some(Frame::Delta),
            5 => Some(Frame::Key),
            _ => None,
        };
        if let Some(kind) = kind {
            if frame.is_some_and(|previous| previous != kind) {
                return Err(Refused::Payload);
            }
            frame = Some(kind);
        }
        bytes = rest;
    }
    if bytes.is_empty() {
        return frame.ok_or(Refused::Payload);
    }
    Err(Refused::Payload)
}

/// Decoder admission for one viewer. Call `default` again after replacing the connection.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Sequence {
    #[default]
    NeedsConfiguration,
    NeedsKeyFrame,
    Decoding,
}

impl Sequence {
    /// A rejected delta is skipped until a decodable keyframe or a fresh encoder arrives.
    /// A seed can paint a preview without making the screen eligible for input.
    pub fn admits(&mut self, packet: Packet<'_>) -> bool {
        match packet {
            Packet::Configuration(_) => *self = Self::NeedsKeyFrame,
            Packet::KeyFrame(_) if *self != Self::NeedsConfiguration => *self = Self::Decoding,
            Packet::DeltaFrame(_) if *self == Self::Decoding => {}
            Packet::SeedJpeg(_) => {}
            Packet::KeyFrame(_) | Packet::DeltaFrame(_) => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &[u8] = &[0, 0, 0, 8, 1, 1, 66, 0, 30, 0xff, 0, 0];
    const KEY: &[u8] = &[0, 0, 0, 7, 2, 0, 0, 0, 2, 0x65, 0x80];
    const DELTA: &[u8] = &[0, 0, 0, 7, 3, 0, 0, 0, 2, 0x41, 0x80];

    #[test]
    fn a_new_viewer_and_encoder_resume_on_a_keyframe() {
        let mut sequence = Sequence::default();
        let config = Packet::decode(CONFIG).unwrap();
        let key = Packet::decode(KEY).unwrap();
        let delta = Packet::decode(DELTA).unwrap();
        assert!(!sequence.admits(key));
        assert!(sequence.admits(config));
        assert!(!sequence.admits(delta));
        assert!(sequence.admits(key));
        assert!(sequence.admits(delta));
        assert!(sequence.admits(config));
        assert!(!sequence.admits(delta));
    }

    #[test]
    fn incomplete_or_mislabeled_chunks_fail_without_a_frame() {
        assert_eq!(Packet::decode(&KEY[..10]), Err(Refused::Length));
        let mut mislabeled = KEY.to_vec();
        mislabeled[4] = 3;
        assert_eq!(Packet::decode(&mislabeled), Err(Refused::Payload));
        let mut partial_nal = DELTA.to_vec();
        partial_nal[8] = 15;
        assert_eq!(Packet::decode(&partial_nal), Err(Refused::Payload));
        let mut unknown = KEY.to_vec();
        unknown[4] = 9;
        assert_eq!(Packet::decode(&unknown), Err(Refused::Tag));
    }
}
