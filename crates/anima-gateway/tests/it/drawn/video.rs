//! The video of the test client, decoded by the library that made it.

use openh264::decoder::Decoder;
use openh264::formats::YUVSource as _;

pub(super) struct Decoding {
    decoder: Decoder,
    unit: Vec<u8>,
    /// Whether a key frame came: nothing decodes before it.
    begun: bool,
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

    /// The pixels of each area in the picture of the access unit that came, which is a key frame when `key` says so.
    pub(super) fn shown(&mut self, key: bool, areas: &[[usize; 4]]) -> Vec<Vec<u8>> {
        assert!(key || self.begun, "a stream starts with a key frame");
        self.begun = true;
        let unit = std::mem::take(&mut self.unit);
        let yuv = self
            .decoder
            .decode(&unit)
            .expect("a stream that decodes")
            .expect("each access unit gives its picture at once");
        let (wide, narrow, _) = yuv.strides();
        let part = |[left, top, width, height]: [usize; 4]| {
            let mut rgb = Vec::with_capacity(width * height * 3);
            for y in top..top + height {
                let bright = &yuv.y()[y * wide..][..wide];
                let colours = [yuv.u(), yuv.v()].map(|plane| &plane[y / 2 * narrow..][..narrow]);
                for x in left..left + width {
                    rgb.extend(bt709([bright[x], colours[0][x / 2], colours[1][x / 2]]));
                }
            }
            rgb
        };
        areas.iter().copied().map(part).collect()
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
