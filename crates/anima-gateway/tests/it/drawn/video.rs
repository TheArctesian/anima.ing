//! The video of the test client, decoded by the library that made it.

use vp8::Decoder;

pub(super) struct Decoding {
    decoder: Decoder,
    frame: Vec<u8>,
    /// Whether a key frame came: nothing decodes before it.
    begun: bool,
}

impl Decoding {
    pub(super) fn new() -> Self {
        Self {
            decoder: Decoder::new().expect("a decoder"),
            frame: Vec::new(),
            begun: false,
        }
    }

    pub(super) fn receive(&mut self, bytes: &[u8]) {
        self.frame.extend(bytes);
    }

    /// The pixels of each area in the picture of the frame that came, which is a key frame when `key` says so.
    pub(super) fn shown(&mut self, key: bool, areas: &[[usize; 4]]) -> Vec<Vec<u8>> {
        assert!(key || self.begun, "a stream starts with a key frame");
        self.begun = true;
        let frame = std::mem::take(&mut self.frame);
        let picture = self
            .decoder
            .decode(&frame)
            .expect("each frame gives its picture at once");
        let matrix = if picture.height > 576 { BT_709 } else { BT_601 };
        let [brightness, sides @ ..] = picture.planes;
        let part = |[left, top, width, height]: [usize; 4]| {
            let mut rgb = Vec::with_capacity(width * height * 3);
            for y in top..top + height {
                let bright = &brightness.bytes[y * brightness.stride..];
                let colours = sides.map(|plane| &plane.bytes[y / 2 * plane.stride..]);
                for x in left..left + width {
                    rgb.extend(colour(
                        matrix,
                        [bright[x], colours[0][x / 2], colours[1][x / 2]],
                    ));
                }
            }
            rgb
        };
        areas.iter().copied().map(part).collect()
    }
}

/// What the red side gives to red and takes from green, then what the blue side takes from green and gives to blue: in
/// 1024ths, for the range of video.
type Matrix = [i32; 4];
const BT_601: Matrix = [1634, 832, 401, 2066];
const BT_709: Matrix = [1836, 546, 218, 2163];

/// The colour that a browser shows.
fn colour(matrix: Matrix, [brightness, blue_side, red_side]: [u8; 3]) -> [u8; 3] {
    let light = (i32::from(brightness) - 16) * 1192;
    let [blue, red] = [blue_side, red_side].map(|side| i32::from(side) - 128);
    let [red_of_red, green_of_red, green_of_blue, blue_of_blue] = matrix;
    [
        light + red_of_red * red,
        light - green_of_red * red - green_of_blue * blue,
        light + blue_of_blue * blue,
    ]
    .map(|part| u8::try_from(((part + 512) / 1024).clamp(0, 255)).expect("a byte"))
}
