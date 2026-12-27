//! The encoder's picture: brightness for each pixel, colour for each square of two by two. The sides are even; an
//! odd side of the screen repeats its last pixels.

use openh264::formats::YUVSource;

use super::{BYTES_PER_PIXEL, Part, Pixels};

/// BT.709 in the range of video (16 to 235), in 65536ths.
const SHIFT: u32 = 16;
const BRIGHTNESS: [i32; 3] = [11_966, 40_254, 4_064];
const BLUE_SIDE: [i32; 3] = [-6_596, -22_189, 28_784];
const RED_SIDE: [i32; 3] = [28_784, -26_145, -2_640];
const BLACK: u8 = 16;
const NO_COLOUR: u8 = 128;
/// The encoder codes blocks of this many pixels: a block with old pixels in it would show them at the edge of a part.
const BLOCK: usize = 16;

pub(super) struct Planes {
    size: (usize, usize),
    brightness: Vec<u8>,
    blue_side: Vec<u8>,
    red_side: Vec<u8>,
}

impl Planes {
    /// A black picture of a screen of `width` by `height` pixels.
    pub(super) fn black(width: usize, height: usize) -> Self {
        let size = (width.next_multiple_of(2), height.next_multiple_of(2));
        let pixels = size.0 * size.1;
        Self {
            size,
            brightness: vec![BLACK; pixels],
            blue_side: vec![NO_COLOUR; pixels / 4],
            red_side: vec![NO_COLOUR; pixels / 4],
        }
    }

    /// Takes the blocks that `part` touches from the screen. `part` has pixels and is inside the screen.
    pub(super) fn draw(&mut self, screen: Pixels<'_>, part: Part) {
        let squares = |from: usize, length: usize, side: usize| {
            let end = (from + length).next_multiple_of(BLOCK).min(side);
            from / BLOCK * BLOCK / 2..end / 2
        };
        let width = self.size.0;
        let square_rows = squares(part.y, part.height, self.size.1);
        let squares = squares(part.x, part.width, width);
        for square_row in square_rows {
            let rows = [2 * square_row, 2 * square_row + 1];
            for y in rows {
                let shown = &mut self.brightness[y * width..][2 * squares.start..2 * squares.end];
                brighten(screen.row(y), 2 * squares.start, shown);
            }
            let colours = square_row * width / 2;
            let colours = colours + squares.start..colours + squares.end;
            tint(
                rows.map(|y| screen.row(y)),
                2 * squares.start,
                (
                    &mut self.blue_side[colours.clone()],
                    &mut self.red_side[colours],
                ),
            );
        }
    }
}

/// The brightness of the pixels of `row` from column `first` on.
fn brighten(row: &[u8], first: usize, shown: &mut [u8]) {
    for (x, shown) in shown.iter_mut().enumerate() {
        *shown = level(BRIGHTNESS, pixel(row, first + x), SHIFT, BLACK);
    }
}

/// The colour of each square of the two `rows` from column `first` on: the mean of its four pixels.
fn tint(rows: [&[u8]; 2], first: usize, (blue_side, red_side): (&mut [u8], &mut [u8])) {
    for (square, (blue, red)) in blue_side.iter_mut().zip(red_side).enumerate() {
        let left = first + 2 * square;
        let square = [(0, 0), (0, 1), (1, 0), (1, 1)];
        let pixels = square.map(|(row, right)| pixel(rows[row], left + right));
        let sum = std::array::from_fn(|part| pixels.iter().map(|pixel| pixel[part]).sum());
        // Two more bits make the sum of four pixels their mean.
        *blue = level(BLUE_SIDE, sum, SHIFT + 2, NO_COLOUR);
        *red = level(RED_SIDE, sum, SHIFT + 2, NO_COLOUR);
    }
}

/// The pixel of column `x`, or the last one beside the screen.
fn pixel(row: &[u8], x: usize) -> [i32; 3] {
    let at = (x * BYTES_PER_PIXEL).min(row.len() - BYTES_PER_PIXEL);
    [row[at], row[at + 1], row[at + 2]].map(i32::from)
}

fn level(weights: [i32; 3], pixel: [i32; 3], shift: u32, from: u8) -> u8 {
    let sum: i32 = weights
        .iter()
        .zip(pixel)
        .map(|(weight, part)| weight * part)
        .sum();
    let level = i32::from(from) + ((sum + (1 << (shift - 1))) >> shift);
    // The weights keep each level from 16 to 240.
    level.to_le_bytes()[0]
}

impl YUVSource for Planes {
    fn dimensions(&self) -> (usize, usize) {
        self.size
    }

    fn strides(&self) -> (usize, usize, usize) {
        (self.size.0, self.size.0 / 2, self.size.0 / 2)
    }

    fn y(&self) -> &[u8] {
        &self.brightness
    }

    fn u(&self) -> &[u8] {
        &self.blue_side
    }

    fn v(&self) -> &[u8] {
        &self.red_side
    }
}
