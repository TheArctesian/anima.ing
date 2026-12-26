//! The video of the test client, decoded by the library that made it.

use openh264::decoder::Decoder;
use openh264::formats::YUVSource as _;

pub(super) struct Decoding {
    decoder: Decoder,
    unit: Vec<u8>,
    /// Whether a key frame came: nothing decodes before it.
    begun: bool,
}

pub(super) struct Shown {
    width: usize,
    rgb: Vec<u8>,
}

impl Decoding {
    pub(super) fn new() -> Self {
        Self {
            decoder: Decoder::new().expect("a decoder"),
            unit: Vec::new(),
            begun: false,
        }
    }

    pub(super) fn receive(&mut self, bytes: &[u8]) {
        self.unit.extend(bytes);
    }

    /// The picture of the access unit that came, which is a key frame when `key` says so.
    pub(super) fn shown(&mut self, key: bool) -> Shown {
        assert!(key || self.begun, "a stream starts with a key frame");
        self.begun = true;
        let unit = std::mem::take(&mut self.unit);
        let yuv = self
            .decoder
            .decode(&unit)
            .expect("a stream that decodes")
            .expect("each access unit gives its picture at once");
        let (width, height) = yuv.dimensions();
        let (wide, narrow, _) = yuv.strides();
        let rgb = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let colour = y / 2 * narrow + x / 2;
                bt709([yuv.y()[y * wide + x], yuv.u()[colour], yuv.v()[colour]])
            })
            .collect();
        Shown { width, rgb }
    }
}

impl Shown {
    pub(super) fn part(&self, [x, y, width, height]: [usize; 4]) -> Vec<u8> {
        (y..y + height)
            .flat_map(|row| {
                let start = (row * self.width + x) * 3;
                self.rgb[start..start + width * 3].iter().copied()
            })
            .collect()
    }
}

/// The colour that a browser shows for BT.709 levels in the range of video, in whole numbers.
fn bt709([brightness, blue_side, red_side]: [u8; 3]) -> [u8; 3] {
    let light = (i32::from(brightness) - 16) * 1192;
    let [blue, red] = [blue_side, red_side].map(|side| i32::from(side) - 128);
    [
        light + 1836 * red,
        light - 546 * red - 218 * blue,
        light + 2163 * blue,
    ]
    .map(|part| u8::try_from(((part + 512) / 1024).clamp(0, 255)).expect("a byte"))
}
