//! Finding what only moved between two pictures of a screen, as a scroll or a dragged window does: the client then
//! copies pixels that it shows, which costs nothing and stays sharp.

mod votes;

use super::changed::{in_pixels, joined};
use super::pixels::Pixels;
use super::{Area, MOST_MOVES, Moved, TILE};

/// Less than this many pixels is cheap to send as it is.
const LEAST_PIXELS: usize = 4 * TILE * TILE;

/// How far pixels moved, to the right and down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Shift {
    right: isize,
    down: isize,
}

impl Shift {
    /// The sides of a screen are at most 8192, so each number fits.
    const fn between(from: (usize, usize), to: (usize, usize)) -> Self {
        Self {
            right: to.0.cast_signed() - from.0.cast_signed(),
            down: to.1.cast_signed() - from.1.cast_signed(),
        }
    }

    const fn length(self) -> usize {
        self.right.unsigned_abs() + self.down.unsigned_abs()
    }

    /// Where the pixels of `to` were; `None` when a part of them was outside a picture of this size.
    fn source_of(self, to: Area, picture: &Pixels) -> Option<Area> {
        let from = Area {
            x: to.x.checked_add_signed(-self.right)?,
            y: to.y.checked_add_signed(-self.down)?,
            ..to
        };
        from.is_inside(picture.width, picture.height)
            .then_some(from)
    }
}

/// Does in `told` the moves of `near` that change something: the client then shows about what `now` has there. Gives
/// those moves, with the ones that are exact noted as such.
pub(super) fn follow_near(told: &mut Pixels, now: &Pixels, near: &[Moved]) -> Vec<Moved> {
    let mut moves = Vec::new();
    for moved in near.iter().take(MOST_MOVES) {
        if !same(told, moved.to(), now, moved.to()) {
            moves.push(Moved {
                near: !same(told, moved.from, now, moved.to()),
                ..*moved
            });
            told.take(moved.to(), now);
        }
    }
    moves
}

/// Does in `told` what brings the most of it to `now` by moving pixels, and adds those moves to `moves` in their order.
/// `changed` are the areas in which the two may differ, each from a tile's column on.
pub(super) fn follow(moves: &mut Vec<Moved>, told: &mut Pixels, now: &Pixels, changed: &[Area]) {
    let pixels: usize = changed.iter().map(|area| area.width * area.height).sum();
    if pixels < LEAST_PIXELS {
        return;
    }
    for shift in votes::shifts(told, now, changed) {
        for to in moved_areas(told, now, changed, shift) {
            // A move before this one may have changed the source.
            let Some(from) = shift.source_of(to, told).filter(|&from| {
                moves.len() < MOST_MOVES && same(told, from, now, to) && !same(told, to, now, to)
            }) else {
                continue;
            };
            told.take(to, now);
            moves.push(Moved {
                from,
                x: to.x,
                y: to.y,
                near: false,
            });
        }
    }
}

/// The areas of `now` whose pixels came from `told` by `shift`, in an order in which one seldom covers the source of
/// a later one.
fn moved_areas(told: &Pixels, now: &Pixels, changed: &[Area], shift: Shift) -> Vec<Area> {
    let compared = Compared { told, now, shift };
    let tiles = compared.moved_tiles(changed);
    let mut areas = joined(&tiles, now.width.div_ceil(TILE));
    for area in &mut areas {
        *area = in_pixels(*area, now.width, now.height);
    }
    areas.retain(|area| area.width * area.height >= LEAST_PIXELS);
    let mut areas: Vec<_> = areas
        .iter()
        .map(|&area| compared.grown(area, room_around(area, &areas)))
        .collect();
    // The one that is farthest along the way goes first.
    areas.sort_unstable_by_key(|area| {
        let along = |at: usize, way: isize| -(at.cast_signed() * way.signum());
        (along(area.y, shift.down), along(area.x, shift.right))
    });
    areas
}

/// `area` with the pixels around it, less than a tile on each side on which none of `areas` begins: growth into another
/// moved area would take its source.
fn room_around(area: Area, areas: &[Area]) -> Area {
    let growth = |beside: Area| {
        if areas
            .iter()
            .any(|other| other.shared_with(beside).is_some())
        {
            0
        } else {
            TILE - 1
        }
    };
    let (right, bottom) = (area.x + area.width, area.y + area.height);
    let row = |y: usize| Area {
        y,
        height: 1,
        ..area
    };
    let column = |x: usize| Area {
        x,
        width: 1,
        ..area
    };
    let x = area.x - area.x.min(growth(column(area.x.saturating_sub(1))));
    let y = area.y - area.y.min(growth(row(area.y.saturating_sub(1))));
    Area {
        x,
        y,
        width: right + growth(column(right)) - x,
        height: bottom + growth(row(bottom)) - y,
    }
}

/// Two pictures of the same size, of which the pixels of one may have come from the other by `shift`.
#[derive(Clone, Copy)]
struct Compared<'a> {
    told: &'a Pixels,
    now: &'a Pixels,
    shift: Shift,
}

impl Compared<'_> {
    fn came(self, to: Area) -> bool {
        let Self { told, now, shift } = self;
        to.is_inside(now.width, now.height)
            && shift
                .source_of(to, told)
                .is_some_and(|from| same(told, from, now, to))
    }

    fn tile_came(self, column: usize, row: usize) -> bool {
        let tile = Area {
            x: column,
            y: row,
            width: 1,
            height: 1,
        };
        self.came(in_pixels(tile, self.now.width, self.now.height))
    }

    /// The grid of tiles that came by the shift.
    fn moved_tiles(self, changed: &[Area]) -> Vec<bool> {
        let columns = self.now.width.div_ceil(TILE);
        let mut tiles = vec![false; columns * self.now.height.div_ceil(TILE)];
        let mut around: Option<Area> = None;
        let in_changed = changed.iter().flat_map(|area| {
            let across = area.x / TILE..(area.x + area.width).div_ceil(TILE);
            (area.y / TILE..(area.y + area.height).div_ceil(TILE))
                .flat_map(move |row| across.clone().map(move |column| (column, row)))
        });
        for (column, row) in in_changed.filter(|&(column, row)| self.tile_came(column, row)) {
            tiles[row * columns + column] = true;
            around = Some(with_tile(around, column, row));
        }
        // Between them are tiles that look the same before and after, as the paper of a page does.
        if let Some(around) = around {
            for row in around.y..around.y + around.height {
                for column in around.x..around.x + around.width {
                    let moved = &mut tiles[row * columns + column];
                    *moved = *moved || self.tile_came(column, row);
                }
            }
        }
        tiles
    }

    /// `area` with the lines of pixels around it, inside `room`, that also came by the shift.
    fn grown(self, mut area: Area, room: Area) -> Area {
        let row = |area: Area, y: usize| Area {
            y,
            height: 1,
            ..area
        };
        let column = |area: Area, x: usize| Area {
            x,
            width: 1,
            ..area
        };
        while area.y > room.y && self.came(row(area, area.y - 1)) {
            area.y -= 1;
            area.height += 1;
        }
        while area.y + area.height < room.y + room.height
            && self.came(row(area, area.y + area.height))
        {
            area.height += 1;
        }
        while area.x > room.x && self.came(column(area, area.x - 1)) {
            area.x -= 1;
            area.width += 1;
        }
        while area.x + area.width < room.x + room.width
            && self.came(column(area, area.x + area.width))
        {
            area.width += 1;
        }
        area
    }
}

/// The smallest area in tiles that holds `around` and the tile at (`column`, `row`).
fn with_tile(around: Option<Area>, column: usize, row: usize) -> Area {
    let Some(around) = around else {
        return Area {
            x: column,
            y: row,
            width: 1,
            height: 1,
        };
    };
    let (x, y) = (around.x.min(column), around.y.min(row));
    Area {
        x,
        y,
        width: (around.x + around.width).max(column + 1) - x,
        height: (around.y + around.height).max(row + 1) - y,
    }
}

/// Whether the pixels of `from` in `told` are those of `to` in `now`; both have the same size.
fn same(told: &Pixels, from: Area, now: &Pixels, to: Area) -> bool {
    told.rows(from).eq(now.rows(to))
}
