//! What the interface refuses, and that a skipped block keeps its old pixels.

use vp8::{Decoder, Encoder, Error, Picture, Size};

const SIZE: Size = Size {
    width: 64,
    height: 48,
};
const PIXELS: usize = SIZE.width * SIZE.height;

/// One brightness everywhere, with no colour.
fn frame(encoder: &mut Encoder, brightness: u8, changed: &[u8]) -> Result<vp8::Frame, Error> {
    encoder.encode(Picture {
        brightness: &[brightness; PIXELS],
        blue_side: &[128; PIXELS / 4],
        red_side: &[128; PIXELS / 4],
        changed,
    })
}

#[test]
fn drs_004_a_block_that_did_not_change_keeps_what_the_client_has() {
    let mut encoder = Encoder::new(SIZE, 30, 1_000).expect("an encoder");
    let mut decoder = Decoder::new().expect("a decoder");
    let first = frame(&mut encoder, 60, &[1; 12]).expect("a frame");
    assert!(first.key);
    decoder.decode(&first.bytes).expect("a picture");
    let mut changed = [0; 12];
    changed[5] = 1;
    let second = frame(&mut encoder, 200, &changed).expect("a frame");
    assert!(!second.key);
    let shown = decoder.decode(&second.bytes).expect("a picture");
    assert_eq!((shown.width, shown.height), (SIZE.width, SIZE.height));
    let brightness = shown.planes[0];
    let at = |x: usize, y: usize| brightness.bytes[y * brightness.stride + x];
    assert!(at(24, 24).abs_diff(200) < 8, "{}", at(24, 24));
    assert!(at(56, 8).abs_diff(60) < 8, "{}", at(56, 8));
}

#[test]
fn drs_004_a_size_a_rate_or_a_plane_that_does_not_fit_is_refused() {
    for (width, height) in [
        (63, 48),
        (64, 47),
        (0, 48),
        (usize::MAX - 1, 2),
        (16_384, 16),
    ] {
        let size = Size { width, height };
        assert_eq!(Encoder::new(size, 30, 1_000).err(), Some(Error::Refused));
    }
    assert_eq!(Encoder::new(SIZE, 0, 1_000).err(), Some(Error::Refused));
    let mut encoder = Encoder::new(SIZE, 30, 1_000).expect("an encoder");
    assert_eq!(frame(&mut encoder, 60, &[1; 11]), Err(Error::Planes));
    let short = Picture {
        brightness: &[0; PIXELS - 1],
        blue_side: &[128; PIXELS / 4],
        red_side: &[128; PIXELS / 4],
        changed: &[1; 12],
    };
    assert_eq!(encoder.encode(short), Err(Error::Planes));
    encoder.set_rate(300).expect("a new rate");
    assert!(frame(&mut encoder, 60, &[1; 12]).expect("a frame").key);
}

#[test]
fn drs_004_bytes_that_are_no_frame_give_no_picture() {
    let mut decoder = Decoder::new().expect("a decoder");
    assert_eq!(decoder.decode(&[]).err(), Some(Error::Failed));
    assert_eq!(decoder.decode(&[1, 2, 3]).err(), Some(Error::Failed));
}
