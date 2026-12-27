//! Which way a part of a screen moved: short runs of the new pixels are looked for in the old ones, and each one that
//! is there votes for the way it came.

use std::cmp::Reverse;
use std::collections::HashMap;

use super::super::{Area, BYTES_PER_PIXEL, TILE, pixels::Pixels};
use super::Shift;

/// The pixels of a run: enough that two runs of text differ.
const RUN: usize = TILE;
/// A run with fewer changes of colour is in many places.
const LEAST_CHANGES: usize = 6;
const MOST_RUNS: usize = 256;
/// Fewer votes come from parts that only look alike.
const LEAST_VOTES: usize = 3;
/// A pattern that fills the screen finds itself everywhere.
const MOST_VOTES: usize = 4096;
/// A scroll in one window while a different one moves, and one more.
const MOST_SHIFTS: usize = 3;

/// The ways from `before` to `now` with the most votes, best first. Each of `changed` starts at a tile's column.
pub(super) fn shifts(before: &Pixels, now: &Pixels, changed: &[Area]) -> Vec<Shift> {
    let runs = Runs::of(before, now, changed);
    let mut votes: HashMap<Shift, usize> = HashMap::new();
    let found = changed
        .iter()
        .flat_map(|&area| (area.y..area.y + area.height).map(move |y| (area, y)))
        .flat_map(|(area, y)| {
            let row = before.run((area.x, y), area.width);
            runs.found_in(row)
                .map(move |(column, run)| Shift::between((area.x + column, y), run))
        })
        .filter(|shift| *shift != Shift::default());
    for shift in found.take(MOST_VOTES) {
        *votes.entry(shift).or_default() += 1;
    }
    let mut best: Vec<_> = votes
        .into_iter()
        .filter(|(_, votes)| *votes >= LEAST_VOTES)
        .collect();
    best.sort_unstable_by_key(|(shift, votes)| (Reverse(*votes), shift.length(), *shift));
    best.truncate(MOST_SHIFTS);
    best.into_iter().map(|(shift, _)| shift).collect()
}

/// Runs of the new pixels by their mark, each with its place; `None` for a mark that is in two places.
struct Runs {
    places: HashMap<u64, Option<(usize, usize)>>,
    /// One bit for the top 16 bits of each mark: most places are no run, and this says so fast. With fewer bits a run
    /// often shares its bit with the plain paper of a page, and then each place of the paper is looked up.
    seen: Vec<u64>,
}

impl Runs {
    fn of(before: &Pixels, now: &Pixels, changed: &[Area]) -> Self {
        let tiles: Vec<_> = changed.iter().copied().flat_map(tiles_of).collect();
        let mut runs = Self {
            places: HashMap::new(),
            seen: vec![0; 1 << (SEEN - 6)],
        };
        for tile in tiles.iter().step_by(tiles.len().div_ceil(MOST_RUNS).max(1)) {
            let place = (tile.y..tile.y + tile.height)
                .map(|y| (tile.x, y))
                .find(|&at| {
                    let run = now.run(at, RUN);
                    run != before.run(at, RUN) && changes(run) >= LEAST_CHANGES
                });
            if let Some(at) = place {
                runs.note(now.run(at, RUN), at);
            }
        }
        runs
    }

    fn note(&mut self, run: &[u8], at: (usize, usize)) {
        let mark = pixels(run).fold(0, with);
        self.places
            .entry(mark)
            .and_modify(|place| *place = None)
            .or_insert(Some(at));
        let (word, bit) = place_of(mark);
        self.seen[word] |= bit;
    }

    /// The columns of `row` at which one of the runs starts, each with the place of that run.
    fn found_in(&self, row: &[u8]) -> impl Iterator<Item = (usize, (usize, usize))> {
        let mut mark = pixels(row).take(RUN - 1).fold(0, with);
        // Nothing leaves the first run.
        let leaving = std::iter::once(0).chain(pixels(row));
        let entering = pixels(row).skip(RUN - 1);
        leaving
            .zip(entering)
            .enumerate()
            .filter_map(move |(column, (left, entered))| {
                mark = with(mark, entered).wrapping_sub(left.wrapping_mul(LEAVES));
                let (word, bit) = place_of(mark);
                if self.seen[word] & bit == 0 {
                    return None;
                }
                let place = self.places.get(&mark).copied().flatten()?;
                Some((column, place))
            })
    }
}

/// The whole tiles of `area` as wide as a run, cut to its rows.
fn tiles_of(area: Area) -> impl Iterator<Item = Area> {
    let bottom = area.y + area.height;
    (area.y..bottom).step_by(TILE).flat_map(move |y| {
        (0..area.width / RUN).map(move |column| Area {
            x: area.x + column * RUN,
            y,
            width: RUN,
            height: TILE.min(bottom - y),
        })
    })
}

fn changes(run: &[u8]) -> usize {
    let (pixels, _) = run.as_chunks::<BYTES_PER_PIXEL>();
    pixels.windows(2).filter(|pair| pair[0] != pair[1]).count()
}

fn pixels(row: &[u8]) -> impl Iterator<Item = u64> {
    let (pixels, _) = row.as_chunks::<BYTES_PER_PIXEL>();
    // Not 0, so that a black pixel counts too.
    pixels
        .iter()
        .map(|&[red, green, blue]| u64::from_le_bytes([red, green, blue, 1, 0, 0, 0, 0]))
}

// The mark of a run is a polynomial of its pixels (Karp and Rabin, 1987), so the next one along a row is a few
// operations from the one before.
const BASE: u64 = 0x9e37_79b9_7f4a_7c15;
/// What a pixel counts for when it is `RUN` places behind the newest one.
const LEAVES: u64 = {
    let (mut power, mut count) = (1_u64, 0);
    while count < RUN {
        power = power.wrapping_mul(BASE);
        count += 1;
    }
    power
};

const fn with(mark: u64, pixel: u64) -> u64 {
    mark.wrapping_mul(BASE).wrapping_add(pixel)
}

/// How many bits of a mark choose its bit in [`Runs::seen`].
const SEEN: u32 = 16;

const fn place_of(mark: u64) -> (usize, u64) {
    let bit = mark >> (u64::BITS - SEEN);
    ((bit >> 6) as usize, 1 << (bit & 63))
}
