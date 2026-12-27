//! The encoder's picture: brightness for each pixel, colour for each square of two by two. The sides are even; an
//! odd side of the screen repeats its last pixels.

use vp8::{BLOCK, Picture, Size};

use super::{BYTES_PER_PIXEL, Part, Pixels};

/// How much red, green and blue count in each level, in 65536ths and in the range of video (16 to 235).
struct Matrix {
    brightness: [i32; 3],
    blue_side: [i32; 3],
    red_side: [i32; 3],
}

const SHIFT: u32 = 16;
const BT_601: Matrix = Matrix {
    brightness: [16_829, 33_039, 6_416],
    blue_side: [-9_714, -19_070, 28_784],
    red_side: [28_784, -24_103, -4_681],
};
const BT_709: Matrix = Matrix {
    brightness: [11_966, 40_254, 4_064],
    blue_side: [-6_596, -22_189, 28_784],
    red_side: [28_784, -26_145, -2_640],
};
/// VP8 cannot say which matrix it has. The `WebKit` of Linux takes BT.709 for a picture of more rows than this and
/// BT.601 for the others, whatever a page asks; the other engines do what the page asks (K4 Section 4).
const MOST_ROWS_OF_BT_601: usize = 576;
const BLACK: u8 = 16;
const NO_COLOUR: u8 = 128;

pub(super) struct Planes {
    size: Size,
    matrix: &'static Matrix,
    brightness: Vec<u8>,
    blue_side: Vec<u8>,
    red_side: Vec<u8>,
    /// 1 for each block that has new pixels since the last frame.
    changed: Vec<u8>,
}

impl Planes {
    /// A black picture of a screen of `width` by `height` pixels.
    pub(super) fn black(width: usize, height: usize) -> Self {
        let size = Size {
            width: width.next_multiple_of(2),
            height: height.next_multiple_of(2),
        };
        let pixels = size.width * size.height;
        let matrix = if size.height > MOST_ROWS_OF_BT_601 {
            &BT_709
        } else {
            &BT_601
        };
        Self {
            size,
            matrix,
            brightness: vec![BLACK; pixels],
            blue_side: vec![NO_COLOUR; pixels / 4],
            red_side: vec![NO_COLOUR; pixels / 4],
            changed: vec![0; size.blocks()],
        }
    }

    pub(super) const fn size(&self) -> Size {
        self.size
    }

    /// The picture as the encoder takes it.
    pub(super) fn coded(&self) -> Picture<'_> {
        Picture {
            brightness: &self.brightness,
            blue_side: &self.blue_side,
            red_side: &self.red_side,
            changed: &self.changed,
        }
    }

    /// The encoder has the picture as it is now.
    pub(super) fn settle(&mut self) {
        self.changed.fill(0);
    }

    /// Takes the blocks that `part` touches from the screen: a block with old pixels in it would show them at the edge
    /// of the part. `part` has pixels and is inside the screen.
    pub(super) fn draw(&mut self, screen: Pixels<'_>, part: Part) {
        let squares = |from: usize, length: usize, side: usize| {
            let end = (from + length).next_multiple_of(BLOCK).min(side);
            from / BLOCK * BLOCK / 2..end / 2
        };
        let width = self.size.width;
        for row in part.y / BLOCK..(part.y + part.height).div_ceil(BLOCK) {
            let first = row * width.div_ceil(BLOCK);
            let columns = part.x / BLOCK..(part.x + part.width).div_ceil(BLOCK);
            self.changed[first + columns.start..first + columns.end].fill(1);
        }
        let square_rows = squares(part.y, part.height, self.size.height);
        let squares = squares(part.x, part.width, width);
        for square_row in square_rows {
            let rows = [2 * square_row, 2 * square_row + 1];
            for y in rows {
                let shown = &mut self.brightness[y * width..][2 * squares.start..2 * squares.end];
                brighten(self.matrix, screen.row(y), 2 * squares.start, shown);
            }
            let colours = square_row * width / 2;
            let colours = colours + squares.start..colours + squares.end;
            tint(
                self.matrix,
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
fn brighten(matrix: &Matrix, row: &[u8], first: usize, shown: &mut [u8]) {
    for (x, shown) in shown.iter_mut().enumerate() {
        *shown = level(matrix.brightness, pixel(row, first + x), SHIFT, BLACK);
    }
}

/// The colour of each square of the two `rows` from column `first` on: the mean of its four pixels.
fn tint(
    matrix: &Matrix,
    rows: [&[u8]; 2],
    first: usize,
    (blue_side, red_side): (&mut [u8], &mut [u8]),
) {
    for (square, (blue, red)) in blue_side.iter_mut().zip(red_side).enumerate() {
        let left = first + 2 * square;
        let square = [(0, 0), (0, 1), (1, 0), (1, 1)];
        let pixels = square.map(|(row, right)| pixel(rows[row], left + right));
        let sum = std::array::from_fn(|part| pixels.iter().map(|pixel| pixel[part]).sum());
        // Two more bits make the sum of four pixels their mean.
        *blue = level(matrix.blue_side, sum, SHIFT + 2, NO_COLOUR);
        *red = level(matrix.red_side, sum, SHIFT + 2, NO_COLOUR);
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
