//! What a decoder gets from the encoder: the decoder here is the one of the same library.

use session_video::{Encoder, Error, Frame, Part, Pixels, takes};
use vp8::Decoder;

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

fn encoded(encoder: &mut Encoder, rgb: &[u8]) -> Frame {
    let (width, height) = encoder.size();
    let screen = Pixels::new(width, height, rgb).expect("the pixels fill the screen");
    encoder
        .draw(screen, whole(width, height))
        .expect("inside the screen");
    encoder.encode().expect("the encoder gives a frame")
}

fn decoded(decoder: &mut Decoder, frame: &Frame) -> ((usize, usize), Vec<u8>) {
    let picture = decoder
        .decode(&frame.bytes)
        .expect("each frame gives its picture at once");
    let (width, height) = (picture.width, picture.height);
    let matrix = if height > 576 { BT_709 } else { BT_601 };
    let [brightness, blue_side, red_side] = picture.planes;
    let mut rgb = Vec::with_capacity(width * height * 3);
    for y in 0..height {
        for x in 0..width {
            let colour = y / 2 * blue_side.stride + x / 2;
            let levels = [
                brightness.bytes[y * brightness.stride + x],
                blue_side.bytes[colour],
                red_side.bytes[colour],
            ];
            rgb.extend_from_slice(&shown(matrix, levels.map(f32::from)));
        }
    }
    ((width, height), rgb)
}

/// What the red side gives to red and takes from green, then what the blue side takes from green and gives to blue.
type Matrix = [f32; 4];
const BT_601: Matrix = [1.402, 0.7141, 0.3441, 1.772];
const BT_709: Matrix = [1.5748, 0.4681, 0.1873, 1.8556];

/// The colour that a browser shows for levels in the range of video.
fn shown(matrix: Matrix, [brightness, blue_side, red_side]: [f32; 3]) -> [u8; 3] {
    let [red_of_red, green_of_red, green_of_blue, blue_of_blue] = matrix;
    let light = (brightness - 16.0) * 255.0 / 219.0;
    let (blue, red) = (
        (blue_side - 128.0) * 255.0 / 224.0,
        (red_side - 128.0) * 255.0 / 224.0,
    );
    [
        red_of_red.mul_add(red, light),
        green_of_red.mul_add(-red, green_of_blue.mul_add(-blue, light)),
        blue_of_blue.mul_add(blue, light),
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
    for number in 0..10 {
        let rgb = picture(WIDTH, HEIGHT, number * 4);
        let frame = encoded(&mut encoder, &rgb);
        assert_eq!(
            frame.key,
            number == 0,
            "only the first frame is a key frame"
        );
        let (size, shown) = decoded(&mut decoder, &frame);
        assert_eq!(size, (WIDTH, HEIGHT));
        assert!(mean_difference(&rgb, &shown) < 4.0);
    }
}

#[test]
fn drs_004_an_odd_picture_decodes_with_its_last_pixels_repeated() {
    let (width, height) = (321, 241);
    let mut encoder = Encoder::new(width, height, 1_000_000).expect("an encoder");
    let rgb = picture(width, height, 0);
    let frame = encoded(&mut encoder, &rgb);
    let (size, shown) = decoded(&mut Decoder::new().expect("a decoder"), &frame);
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
fn k4_the_colours_are_bt_601_up_to_576_rows_and_bt_709_above() {
    for height in [576, 578] {
        let mut encoder = Encoder::new(64, height, 4_000_000).expect("an encoder");
        let rgb = [40, 220, 60].repeat(64 * height);
        let frame = encoded(&mut encoder, &rgb);
        let (_, shown) = decoded(&mut Decoder::new().expect("a decoder"), &frame);
        // The other matrix makes this green 27 levels darker or lighter.
        let green = shown[1].abs_diff(220);
        assert!(green < 10, "{green} levels beside it at {height} rows");
    }
}

#[test]
fn drs_004_only_the_part_that_is_drawn_changes_and_the_rest_costs_nothing() {
    let mut encoder = Encoder::new(WIDTH, HEIGHT, 1_000_000).expect("an encoder");
    let mut decoder = Decoder::new().expect("a decoder");
    let first = picture(WIDTH, HEIGHT, 0);
    for _ in 0..10 {
        let frame = encoded(&mut encoder, &first);
        decoded(&mut decoder, &frame);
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
    let frame = encoder.encode().expect("a frame");
    assert!(frame.bytes.len() < 1_000, "{} bytes", frame.bytes.len());
    let (_, shown) = decoded(&mut decoder, &frame);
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
