//! Where the client shows pixels of video. They are not sharp, so a part that stays still for a moment is sent
//! again as a picture (DRS-006).
//!
//! The caller gives the time, counted from the start of the session.

use std::time::Duration;

use crate::screen::{Area, Moved, TILE};

/// Long enough that a scroll or a drag does not send each of its steps twice, too short to see the soft text.
const STILL: Duration = Duration::from_millis(300);
/// Tiles beside each other go as one picture; a short one keeps each frame near its share of the rate.
const MOST_IN_ONE: usize = 8;

/// The tiles of the shown screen, each with the time of its latest pixels of video.
#[derive(Debug)]
pub struct Soft {
    screen: (usize, usize),
    columns: usize,
    since: Vec<Option<Duration>>,
}

impl Soft {
    /// A client that shows no pixel of video yet on its screen of `width` by `height`.
    #[must_use]
    pub fn none(width: usize, height: usize) -> Self {
        let columns = width.div_ceil(TILE);
        Self {
            screen: (width, height),
            columns,
            since: vec![None; columns * height.div_ceil(TILE)],
        }
    }

    /// The client drew `area` from video.
    pub fn drew(&mut self, area: Area, now: Duration) {
        for tile in self.tiles(area) {
            self.since[tile] = Some(now);
        }
    }

    /// The client moved pixels it shows: soft ones are soft in their new place too.
    pub fn moved(&mut self, moved: &Moved, now: Duration) {
        let soft = self
            .tiles(moved.from)
            .into_iter()
            .any(|tile| self.since[tile].is_some());
        if soft {
            let to = Area {
                x: moved.x,
                y: moved.y,
                ..moved.from
            };
            self.drew(to, now);
        }
    }

    /// When the next part has been still for long enough; `None` when every part is sharp.
    #[must_use]
    pub fn due(&self) -> Option<Duration> {
        self.since
            .iter()
            .flatten()
            .min()
            .map(|since| *since + STILL)
    }

    /// A part that is still and soft at `now`; it counts as sharp from here on.
    pub fn next_still(&mut self, now: Duration) -> Option<Area> {
        let still = |since: &Option<Duration>| since.is_some_and(|since| since + STILL <= now);
        let first = self.since.iter().position(still)?;
        let (column, row) = (first % self.columns, first / self.columns);
        let count = self.since[first..]
            .iter()
            .take(MOST_IN_ONE.min(self.columns - column))
            .take_while(|since| still(since))
            .count();
        self.since[first..first + count].fill(None);
        let (x, y) = (column * TILE, row * TILE);
        Some(Area {
            x,
            y,
            width: (count * TILE).min(self.screen.0 - x),
            height: TILE.min(self.screen.1 - y),
        })
    }

    /// The tiles that `area`, which is inside the screen, touches.
    fn tiles(&self, area: Area) -> Vec<usize> {
        let columns = area.x / TILE..(area.x + area.width).div_ceil(TILE);
        (area.y / TILE..(area.y + area.height).div_ceil(TILE))
            .flat_map(|row| {
                columns
                    .clone()
                    .map(move |column| row * self.columns + column)
            })
            .collect()
    }
}
