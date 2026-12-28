//! What a decoder gets from the encoder: the decoder here is the one of the same library.

use openh264::decoder::Decoder;
use openh264::formats::YUVSource as _;
use session_video::{AccessUnit, Encoder, Error, Part, Pixels, takes};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;

/// A picture with an edge, a ramp and a flat part; `shift` moves the edge.
fn picture(width: usize, height: usize, shift: usize) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(width * height * 3);
    for y in 0..height {
        for x in 0..width {
            let ramp = u8::try_from(x * 255 / width).unwrap_or(u8::MAX);
            let pixel = if y < height / 2 {
                [ramp, 128, 255 - ramp]
            } else if x < width / 4 + shift {
                [200, 30, 30]
            } else {
                [30, 160, 60]
            };
            rgb.extend_from_slice(&pixel);
        }
    }
    rgb
}

const fn whole(width: usize, height: usize) -> Part {
    Part {
        x: 0,
        y: 0,
        width,
        height,
    }
}

fn encoded(encoder: &mut Encoder, rgb: &[u8]) -> AccessUnit {
    let (width, height) = encoder.size();
    let screen = Pixels::new(width, height, rgb).expect("the pixels fill the screen");
    encoder
        .draw(screen, whole(width, height))
        .expect("inside the screen");
    encoder.encode().expect("the encoder gives a frame")
}

fn decoded(decoder: &mut Decoder, unit: &AccessUnit) -> ((usize, usize), Vec<u8>) {
    let yuv = decoder
        .decode(&unit.bytes)
        .expect("a stream that decodes")
        .expect("each access unit gives its picture at once");
    let (width, height) = yuv.dimensions();
    let (wide, narrow, _) = yuv.strides();
    let mut rgb = Vec::with_capacity(width * height * 3);
    for y in 0..height {
        for x in 0..width {
            let colour = y / 2 * narrow + x / 2;
            let levels = [yuv.y()[y * wide + x], yuv.u()[colour], yuv.v()[colour]];
            rgb.extend_from_slice(&shown(levels.map(f32::from)));
        }
    }
    ((width, height), rgb)
}

/// The colour that a browser shows for BT.709 levels in the range of video.
fn shown([brightness, blue_side, red_side]: [f32; 3]) -> [u8; 3] {
    let light = (brightness - 16.0) * 255.0 / 219.0;
    let (blue, red) = (
        (blue_side - 128.0) * 255.0 / 224.0,
        (red_side - 128.0) * 255.0 / 224.0,
    );
    [
        1.5748f32.mul_add(red, light),
        0.4681f32.mul_add(-red, 0.1873f32.mul_add(-blue, light)),
        1.8556f32.mul_add(blue, light),
    ]
    .map(|part| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the value is inside a byte"
        )]
        let byte = part.round().clamp(0.0, 255.0) as u8;
        byte
    })
}

fn mean_difference(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    let sum: u32 = a
        .iter()
        .zip(b)
        .map(|(a, b)| u32::from(a.abs_diff(*b)))
        .sum();
    f64::from(sum) / f64::from(u32::try_from(a.len()).expect("a small picture"))
}

#[test]
fn drs_004_each_frame_decodes_at_once_to_its_own_picture() {
    let mut encoder = Encoder::new(WIDTH, HEIGHT, 1_000_000).expect("an encoder");
    let mut decoder = Decoder::new().expect("a decoder");
    for frame in 0..10 {
        let rgb = picture(WIDTH, HEIGHT, frame * 4);
        let unit = encoded(&mut encoder, &rgb);
        assert_eq!(unit.key, frame == 0, "only the first frame is a key frame");
        assert!(unit.bytes.starts_with(&[0, 0, 0, 1]));
        let (size, shown) = decoded(&mut decoder, &unit);
        assert_eq!(size, (WIDTH, HEIGHT));
        assert!(mean_difference(&rgb, &shown) < 4.0);
    }
}

#[test]
fn drs_004_an_odd_picture_decodes_with_its_last_pixels_repeated() {
    let (width, height) = (321, 241);
    let mut encoder = Encoder::new(width, height, 1_000_000).expect("an encoder");
    let rgb = picture(width, height, 0);
    let unit = encoded(&mut encoder, &rgb);
    let (size, shown) = decoded(&mut Decoder::new().expect("a decoder"), &unit);
    assert_eq!(size, (322, 242));
    let kept: Vec<u8> = shown
        .chunks_exact(size.0 * 3)
        .take(height)
        .flat_map(|row| &row[..width * 3])
        .copied()
        .collect();
    assert!(mean_difference(&rgb, &kept) < 4.0);
}

#[test]
fn drs_004_only_the_part_that_is_drawn_changes_and_the_rest_costs_nothing() {
    let mut encoder = Encoder::new(WIDTH, HEIGHT, 1_000_000).expect("an encoder");
    let mut decoder = Decoder::new().expect("a decoder");
    let first = picture(WIDTH, HEIGHT, 0);
    for _ in 0..10 {
        let unit = encoded(&mut encoder, &first);
        decoded(&mut decoder, &unit);
    }
    let new = vec![250; WIDTH * HEIGHT * 3];
    let screen = Pixels::new(WIDTH, HEIGHT, &new).expect("a screen");
    // Odd corners: the squares that the part touches are drawn whole.
    let part = Part {
        x: 33,
        y: 17,
        width: 61,
        height: 45,
    };
    encoder.draw(screen, part).expect("inside the screen");
    let unit = encoder.encode().expect("a frame");
    assert!(unit.bytes.len() < 1_000, "{} bytes", unit.bytes.len());
    let (_, shown) = decoded(&mut decoder, &unit);
    let row = |rgb: &[u8], y: usize, x: std::ops::Range<usize>| {
        rgb[(y * WIDTH + x.start) * 3..(y * WIDTH + x.end) * 3].to_vec()
    };
    assert!(mean_difference(&row(&shown, 40, 40..90), &row(&new, 40, 40..90)) < 4.0);
    assert!(mean_difference(&row(&shown, 40, 120..320), &row(&first, 40, 120..320)) < 6.0);
}

/// Noise that is new in each frame needs more bits than any rate here gives.
fn noise(seed: u32) -> Vec<u8> {
    let mut state = seed.wrapping_mul(2_654_435_761) | 1;
    (0..WIDTH * HEIGHT * 3)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state.to_le_bytes()[1] / 4 + 96
        })
        .collect()
}

fn mean_bytes(encoder: &mut Encoder, seeds: std::ops::Range<u32>) -> usize {
    let frames = seeds.len();
    let bytes: usize = seeds
        .map(|seed| encoded(encoder, &noise(seed)).bytes.len())
        .sum();
    bytes / frames
}

#[test]
fn drs_005_a_new_rate_changes_the_size_of_the_next_frames_with_no_key_frame() {
    let mut encoder = Encoder::new(WIDTH, HEIGHT, 600_000).expect("an encoder");
    encoded(&mut encoder, &noise(0));
    mean_bytes(&mut encoder, 1..31);
    let fast = mean_bytes(&mut encoder, 31..61);
    encoder.set_rate(200_000);
    let first = encoded(&mut encoder, &noise(61));
    assert!(!first.key);
    mean_bytes(&mut encoder, 62..92);
    let slow = mean_bytes(&mut encoder, 92..122);
    encoder.set_rate(600_000);
    mean_bytes(&mut encoder, 122..152);
    let again = mean_bytes(&mut encoder, 152..182);
    assert!(slow * 3 / 2 < fast, "{slow} bytes after {fast}");
    assert!(slow * 3 / 2 < again, "{again} bytes after {slow}");
}

#[test]
fn drs_004_a_picture_that_the_encoder_does_not_take_is_refused() {
    assert!(takes(3840, 2160) && takes(2160, 3840) && takes(16, 16));
    assert!(!takes(3841, 100) && !takes(2161, 2161) && !takes(15, 200));
    assert_eq!(Encoder::new(8192, 8192, 1).err(), Some(Error::Size));
    let mut encoder = Encoder::new(16, 16, u32::MAX).expect("the smallest picture");
    assert!(Pixels::new(16, 16, &[0; 3]).is_err());
    let rgb = [0; 16 * 16 * 3];
    let screen = Pixels::new(16, 16, &rgb).expect("a screen");
    for part in [
        whole(17, 1),
        Part {
            x: usize::MAX,
            ..whole(2, 2)
        },
    ] {
        assert_eq!(encoder.draw(screen, part), Err(Error::OutsideScreen));
    }
    let other = Pixels::new(8, 32, &rgb).expect("a screen");
    assert_eq!(encoder.draw(other, whole(1, 1)), Err(Error::OutsideScreen));
    for value in 0..5 {
        encoder.set_rate(u32::from(value) * 50_000_000);
        encoded(&mut encoder, &[value; 16 * 16 * 3]);
    }
}
