//! A picture as rows of pixels, with the rectangles that a screen reads, writes and compares.

use super::{Area, BYTES_PER_PIXEL, OutsideScreen};

pub(super) struct Pixels {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) rgb: Vec<u8>,
}

impl Pixels {
    pub(super) fn black(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rgb: vec![0; width * height * BYTES_PER_PIXEL],
        }
    }

    /// The bytes of one row of `area`.
    pub(super) fn row_bytes(&self, area: Area) -> Result<usize, OutsideScreen> {
        if area.is_inside(self.width, self.height) {
            Ok(area.width * BYTES_PER_PIXEL)
        } else {
            Err(OutsideScreen)
        }
    }

    /// `width` pixels from (`x`, `y`) to the right; all of them are in the picture.
    pub(super) fn run(&self, (x, y): (usize, usize), width: usize) -> &[u8] {
        &self.rgb[self.at(x, y)..][..width * BYTES_PER_PIXEL]
    }

    pub(super) fn run_mut(&mut self, (x, y): (usize, usize), width: usize) -> &mut [u8] {
        let start = self.at(x, y);
        &mut self.rgb[start..][..width * BYTES_PER_PIXEL]
    }

    /// The rows of `area`, which is in the picture, top to bottom.
    pub(super) fn rows(&self, area: Area) -> impl Iterator<Item = &[u8]> {
        (area.y..area.y + area.height).map(move |y| self.run((area.x, y), area.width))
    }

    /// Takes the pixels of `area`, which is in both pictures, from `other`.
    pub(super) fn take(&mut self, area: Area, other: &Self) {
        for (y, row) in (area.y..).zip(other.rows(area)) {
            self.run_mut((area.x, y), area.width).copy_from_slice(row);
        }
    }

    const fn at(&self, x: usize, y: usize) -> usize {
        (y * self.width + x) * BYTES_PER_PIXEL
    }
}
