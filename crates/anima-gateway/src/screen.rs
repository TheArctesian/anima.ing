//! The gateway's copy of a device's screen, and what changed on it since the client was
//! last told: a device often repeats pixels, so only pixels that differ count as changed.

mod area;
mod changed;
mod moving;
mod pixels;

pub use area::Area;
use changed::ChangedTiles;
pub use changed::TILE;
use pixels::Pixels;

/// Each pixel is three bytes: red, green, blue.
pub const BYTES_PER_PIXEL: usize = 3;
/// The longest side of a screen: the largest size the Guacamole tunnel carries (K4 Section 4).
pub const MAX_SIDE: usize = 8192;
/// The most moves told to the client in one frame, about 3 kB; what else moved is sent as pixels.
pub const MOST_MOVES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a screen side must be from 1 to {MAX_SIDE} pixels")]
pub struct BadSize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the area is not inside the screen")]
pub struct OutsideScreen;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WriteError {
    #[error(transparent)]
    OutsideScreen(#[from] OutsideScreen),
    #[error("the pixels do not fill the area")]
    WrongLength,
}

/// Pixels that moved on the screen: the client copies `from`, as it shows it, to the
/// same-sized area whose corner is (`x`, `y`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved {
    pub from: Area,
    pub x: usize,
    pub y: usize,
    /// The client then shows pixels that are near the right ones, less than a pixel beside their place.
    pub near: bool,
}

impl Moved {
    pub(crate) const fn to(&self) -> Area {
        Area {
            x: self.x,
            y: self.y,
            ..self.from
        }
    }
}

/// What changed on the screen since the last [`Screen::take_changes`]. A client that has
/// the screen as it was then gets the screen as it is now by doing `moved` in order and
/// then drawing `areas`, other than where it did a move that is `near`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changes {
    /// The screen got a new size (or is new): the client must set its own size first.
    pub resized: bool,
    pub moved: Vec<Moved>,
    /// The parts to send again. They do not overlap, lie inside the screen and are ordered
    /// by row, then by column.
    pub areas: Vec<Area>,
}

pub struct Screen {
    now: Pixels,
    /// The screen as the client shows it after the changes that were taken.
    told: Pixels,
    /// Where the two may differ.
    changed: ChangedTiles,
    resized: bool,
    /// The pixels of an area while it moves; kept so a scroll does not allocate each time.
    moving: Vec<u8>,
}

impl Screen {
    /// A black screen that the client has not seen.
    ///
    /// # Errors
    /// [`BadSize`] when a side is 0 or longer than [`MAX_SIDE`].
    pub fn new(width: usize, height: usize) -> Result<Self, BadSize> {
        let sides = 1..=MAX_SIDE;
        if !sides.contains(&width) || !sides.contains(&height) {
            return Err(BadSize);
        }
        Ok(Self {
            now: Pixels::black(width, height),
            told: Pixels::black(width, height),
            changed: ChangedTiles::all(width, height),
            resized: true,
            moving: Vec::new(),
        })
    }

    #[must_use]
    pub const fn width(&self) -> usize {
        self.now.width
    }

    #[must_use]
    pub const fn height(&self) -> usize {
        self.now.height
    }

    /// All pixels, row by row.
    pub(crate) fn rgb(&self) -> &[u8] {
        &self.now.rgb
    }

    /// The device announced a screen size. A new size starts the copy again, black and
    /// unseen; the size the screen already has changes nothing.
    ///
    /// # Errors
    /// [`BadSize`] as [`Screen::new`]; the screen is then unchanged.
    pub fn resize(&mut self, width: usize, height: usize) -> Result<(), BadSize> {
        if (width, height) == (self.width(), self.height()) {
            return Ok(());
        }
        let sides = 1..=MAX_SIDE;
        if !sides.contains(&width) || !sides.contains(&height) {
            return Err(BadSize);
        }
        // Freed first, so the old and the new copy are never both in memory.
        self.now.rgb = Vec::new();
        self.told.rgb = Vec::new();
        *self = Self::new(width, height)?;
        Ok(())
    }

    /// Writes `rgb`, row by row, into `area`. Only pixels that differ from the copy count
    /// as changed.
    ///
    /// # Errors
    /// [`WriteError`] when `area` is not inside the screen or `rgb` does not fill it; the screen is then unchanged.
    pub fn write(&mut self, area: Area, rgb: &[u8]) -> Result<(), WriteError> {
        let row_bytes = self.now.row_bytes(area)?;
        if area.pixels().map(|pixels| pixels * BYTES_PER_PIXEL) != Some(rgb.len()) {
            return Err(WriteError::WrongLength);
        }
        if row_bytes == 0 {
            return Ok(());
        }
        for (y, new) in (area.y..).zip(rgb.chunks_exact(row_bytes)) {
            let old = self.now.run_mut((area.x, y), area.width);
            // Most rows a device repeats are equal as a whole: one comparison, no tile work.
            if old != new {
                self.changed.mark_differences((area.x, y), old, new);
                old.copy_from_slice(new);
            }
        }
        Ok(())
    }

    /// Copies the pixels of `from` to the same-sized area whose corner is (`x`, `y`), as a
    /// device asks when it scrolls or moves a window. The areas may overlap. The work is in
    /// proportion to the area, so the caller limits how many moves a device may ask for.
    ///
    /// # Errors
    /// [`OutsideScreen`] when either area is not inside the screen; the screen is then unchanged.
    pub fn move_area(&mut self, from: Area, x: usize, y: usize) -> Result<(), OutsideScreen> {
        let to = Area { x, y, ..from };
        self.now.row_bytes(to)?;
        self.now.row_bytes(from)?;
        if to == from {
            return Ok(());
        }
        let mut moving = std::mem::take(&mut self.moving);
        moving.clear();
        for row in self.now.rows(from) {
            moving.extend_from_slice(row);
        }
        let written = self.write(to, &moving).map_err(|_| OutsideScreen);
        self.moving = moving;
        written
    }

    /// The rows of `area`, top to bottom, each as its pixels' bytes.
    ///
    /// # Errors
    /// [`OutsideScreen`] when `area` is not inside the screen.
    pub fn rows(&self, area: Area) -> Result<impl Iterator<Item = &[u8]>, OutsideScreen> {
        self.now.row_bytes(area)?;
        Ok(self.now.rows(area))
    }

    /// The client no longer has what it was told: the whole screen counts as new, as after
    /// [`Screen::new`], and keeps its pixels.
    pub fn forget_what_was_told(&mut self) {
        self.changed = ChangedTiles::all(self.width(), self.height());
        self.resized = true;
    }

    #[must_use]
    pub fn has_changes(&self) -> bool {
        self.resized || self.changed.any()
    }

    /// What changed since the last call; after it nothing counts as changed.
    pub fn take_changes(&mut self) -> Changes {
        self.take_changes_after(&[])
    }

    /// As [`Screen::take_changes`], for a client that first does the moves of `near`: they bring what it shows near to
    /// the screen as it is now.
    pub(crate) fn take_changes_after(&mut self, near: &[Moved]) -> Changes {
        let resized = std::mem::take(&mut self.resized);
        let mut areas = self.changed.take(self.width(), self.height());
        let mut moved = Vec::new();
        if !resized {
            if !near.is_empty() {
                moved = moving::follow_near(&mut self.told, &self.now, near);
                areas = self.differences(&areas);
            }
            moving::follow(&mut moved, &mut self.told, &self.now, &areas);
            areas = self.differences(&areas);
        }
        for &area in &areas {
            self.told.take(area, &self.now);
        }
        Changes {
            resized,
            moved,
            areas,
        }
    }

    /// The parts of `areas` that the client does not have. No tile counts as changed before or after it.
    fn differences(&mut self, areas: &[Area]) -> Vec<Area> {
        for &area in areas {
            let rows = self.told.rows(area).zip(self.now.rows(area));
            for (y, (told, now)) in (area.y..).zip(rows) {
                if told != now {
                    self.changed.mark_differences((area.x, y), told, now);
                }
            }
        }
        self.changed.take(self.width(), self.height())
    }
}
