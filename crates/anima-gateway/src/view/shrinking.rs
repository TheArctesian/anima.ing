//! A smaller picture of the device's screen. It is made again for each change, while the answers and the keys of the
//! client wait, so it adds whole rows before it looks at single pixels. Pure.

use super::scaled;
use crate::screen::{Area, BYTES_PER_PIXEL, Screen};

/// The pixels of the device under one pixel of the smaller picture, on one axis.
#[derive(Clone, Copy)]
struct Under {
    first: usize,
    count: usize,
}

impl Under {
    /// Under the pixel `at` of `shown`, which show `real` pixels.
    fn pixel(at: usize, shown: usize, real: usize) -> Self {
        let first = scaled(at, real, shown);
        let count = scaled(at + 1, real, shown).max(first + 1).min(real) - first;
        Self { first, count }
    }
}

/// Makes the part of `shown` again that shows `area`: each pixel is the mean of the pixels of `source` that it covers.
pub(super) fn shrink(device: &Screen, source: Area, area: Area, shown: &mut Screen) {
    let Some(area) = area.shared_with(source) else {
        return;
    };
    let (width, height) = (shown.width(), shown.height());
    let (left, top) = (area.x - source.x, area.y - source.y);
    let (right, bottom) = (left + area.width, top + area.height);
    let columns =
        scaled(left, width, source.width)..(scaled(right, width, source.width) + 1).min(width);
    let rows =
        scaled(top, height, source.height)..(scaled(bottom, height, source.height) + 1).min(height);
    let part = Area {
        x: columns.start,
        y: rows.start,
        width: columns.len(),
        height: rows.len(),
    };
    let mut columns: Vec<Under> = columns
        .map(|x| Under::pixel(x, width, source.width))
        .collect();
    let first = columns.first().map_or(0, |under| under.first);
    let end = columns.last().map_or(0, |under| under.first + under.count);
    for under in &mut columns {
        under.first -= first;
    }
    let mut pixels = Vec::with_capacity(part.width * part.height * BYTES_PER_PIXEL);
    let mut sums = vec![0; (end - first) * BYTES_PER_PIXEL];
    for y in rows {
        let under = Under::pixel(y, height, source.height);
        let covered = Area {
            x: source.x + first,
            y: source.y + under.first,
            width: end - first,
            height: under.count,
        };
        let Ok(covered) = device.rows(covered) else {
            return;
        };
        add(covered, &mut sums);
        push_means(&sums, under.count, &columns, &mut pixels);
    }
    // Inside `shown`, and filled: this cannot fail.
    let _ = shown.write(part, &pixels);
}

/// The sum of each column of `rows`.
fn add<'a>(rows: impl Iterator<Item = &'a [u8]>, sums: &mut [u32]) {
    sums.fill(0);
    for row in rows {
        for (sum, part) in sums.iter_mut().zip(row) {
            *sum += u32::from(*part);
        }
    }
}

/// The bits after the point of a [`share`].
const FRACTION: u32 = 40;

/// One part of `count`, rounded up. A sum of `count` bytes times this is their mean, rounded down as a division does,
/// up to 65,000 bytes; beyond that it is at most one more. It takes a fraction of the time of a division.
const fn share(count: usize) -> u64 {
    (1_u64 << FRACTION).div_ceil(count as u64)
}

/// The means of a row of the smaller picture, of which `sums` has the sums of its `rows` rows.
fn push_means(sums: &[u32], rows: usize, columns: &[Under], pixels: &mut Vec<u8>) {
    // The columns under two pixels differ by at most one.
    let fewest = columns.iter().map(|under| under.count).min().unwrap_or(1);
    let shares = [share(rows * fewest), share(rows * (fewest + 1))];
    let (sums, _) = sums.as_chunks::<BYTES_PER_PIXEL>();
    for under in columns {
        let mut whole = [0; BYTES_PER_PIXEL];
        for pixel in &sums[under.first..][..under.count] {
            for (sum, part) in whole.iter_mut().zip(pixel) {
                *sum += u64::from(*part);
            }
        }
        let share = shares[under.count - fewest];
        pixels.extend_from_slice(&whole.map(|sum| ((sum * share) >> FRACTION).to_le_bytes()[0]));
    }
}
