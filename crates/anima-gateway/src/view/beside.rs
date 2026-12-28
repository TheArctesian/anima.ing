//! How far beside their right place a client shows pixels of a smaller picture. A move on the device's screen is seldom
//! a whole number of pixels there, so each one leaves a rest; the next one takes it into account, and many small moves
//! do not add up to a wrong place. Pure.

use crate::screen::{Area, Moved, TILE};

/// A length of the smaller picture as a fraction of a pixel, with the length of the device's screen under it.
#[derive(Clone, Copy, Debug)]
struct Scale {
    shown: usize,
    real: usize,
}

/// The two ends of a moved area on one axis, and its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Side {
    from: usize,
    to: usize,
    length: usize,
}

impl Scale {
    const fn on_client(self, at: usize) -> usize {
        at * self.shown / self.real
    }

    /// `side` in the smaller picture with each pixel that holds a part of it, and the new rest. The rests are in parts
    /// of a pixel of which `real` are one pixel.
    fn nearest(self, side: Side, rest: isize) -> (Side, isize) {
        let (shown, real) = (self.shown.cast_signed(), self.real.cast_signed());
        let way = (side.to.cast_signed() - side.from.cast_signed()) * shown;
        let steps = (2 * (way - rest) + real).div_euclid(2 * real);
        let rest = rest + steps * real - way;
        // Both ends stay inside the picture.
        let first = self.on_client(side.to).cast_signed().max(steps);
        let end = (self.on_client(side.to + side.length) + 1).min(self.shown);
        let end = end.cast_signed().min(shown + steps);
        let nearest = Side {
            from: (first - steps).unsigned_abs(),
            to: first.unsigned_abs(),
            length: usize::try_from(end - first).unwrap_or(0),
        };
        (nearest, rest)
    }
}

/// The rest of each tile of a smaller picture of `source`, a part of the device's screen.
#[derive(Debug)]
pub(super) struct Beside {
    source: Area,
    across: Scale,
    down: Scale,
    columns: usize,
    rests: Vec<(isize, isize)>,
}

impl Beside {
    /// Each pixel is at its place in the picture of `width` by `height`.
    pub(super) fn none(source: Area, (width, height): (usize, usize)) -> Self {
        let columns = width.div_ceil(TILE);
        Self {
            source,
            across: Scale {
                shown: width,
                real: source.width,
            },
            down: Scale {
                shown: height,
                real: source.height,
            },
            columns,
            rests: vec![(0, 0); columns * height.div_ceil(TILE)],
        }
    }

    /// Where the client copies the pixels of `moved`, a move on the device's screen; `None` when it shows none of them.
    pub(super) fn follow(&mut self, moved: &Moved) -> Option<Moved> {
        let to = moved.to().shared_with(self.source)?;
        let from = Area {
            x: moved.from.x + (to.x - moved.x),
            y: moved.from.y + (to.y - moved.y),
            ..to
        };
        let kept = from.shared_with(self.source)?;
        let across = Side {
            from: kept.x - self.source.x,
            to: to.x + (kept.x - from.x) - self.source.x,
            length: kept.width,
        };
        let down = Side {
            from: kept.y - self.source.y,
            to: to.y + (kept.y - from.y) - self.source.y,
            length: kept.height,
        };
        let rest = self.rests[self.tile_in_the_middle(across, down)];
        let (across, rest_across) = self.across.nearest(across, rest.0);
        let (down, rest_down) = self.down.nearest(down, rest.1);
        if across.length == 0 || down.length == 0 {
            return None;
        }
        let moved = Moved {
            from: Area {
                x: across.from,
                y: down.from,
                width: across.length,
                height: down.length,
            },
            x: across.to,
            y: down.to,
            near: true,
        };
        self.set(moved.to(), (rest_across, rest_down));
        Some(moved)
    }

    /// The client got the pixels of `area` of the smaller picture: they are at their place.
    pub(super) fn drew(&mut self, area: Area) {
        self.set(area, (0, 0));
    }

    fn tile_in_the_middle(&self, across: Side, down: Side) -> usize {
        let column = self.across.on_client(across.from + across.length / 2) / TILE;
        let row = self.down.on_client(down.from + down.length / 2) / TILE;
        row * self.columns + column
    }

    fn set(&mut self, area: Area, rest: (isize, isize)) {
        for row in area.y / TILE..(area.y + area.height).div_ceil(TILE) {
            let first = row * self.columns;
            let across = area.x / TILE..(area.x + area.width).div_ceil(TILE);
            self.rests[first + across.start..first + across.end].fill(rest);
        }
    }
}
