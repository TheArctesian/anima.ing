//! The device's screen, or a smaller picture of it when it does not fit the client's view. Pure.
//! Shrinking before encoding saves link bytes and work; only the changed parts are made again.

mod beside;

use beside::Beside;

use crate::screen::{Area, BYTES_PER_PIXEL, Changes, MAX_SIDE, Moved, Screen};

/// What a client may show of pixels that moved, in a smaller picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moves {
    /// Only the right pixels.
    Exact,
    /// For a moment also pixels that are less than one pixel beside their place, as a client of video does.
    Near,
}

pub struct View {
    client: (usize, usize),
    region: Option<Area>,
    source: Area,
    /// The smaller picture; `None` while the device's screen fits the client's view.
    shown: Option<Smaller>,
}

struct Smaller {
    screen: Screen,
    beside: Beside,
}

const fn scaled(a: usize, b: usize, c: usize) -> usize {
    a * b / c
}

fn fitted(device: (usize, usize), client: (usize, usize)) -> Option<(usize, usize)> {
    if device.0 <= client.0 && device.1 <= client.1 {
        return None;
    }
    // The side that needs the smaller factor decides.
    let by_width = device.1 * client.0 <= device.0 * client.1;
    let (width, height) = if by_width {
        (client.0, scaled(device.1, client.0, device.0))
    } else {
        (scaled(device.0, client.1, device.1), client.1)
    };
    Some((width.max(1), height.max(1)))
}

impl View {
    #[must_use]
    pub fn new(device: &Screen, client: (usize, usize)) -> Self {
        let mut view = Self {
            client: (client.0.clamp(1, MAX_SIDE), client.1.clamp(1, MAX_SIDE)),
            region: None,
            source: whole(device),
            shown: None,
        };
        view.start_again(device);
        view
    }

    /// When the new size changes what is shown, the picture starts again with the next [`View::take_changes`].
    pub fn set_client(&mut self, client: (usize, usize), device: &mut Screen) {
        let area = self.region.unwrap_or_else(|| whole(device));
        let real = (area.width, area.height);
        let before = fitted(real, self.client);
        self.client = (client.0.clamp(1, MAX_SIDE), client.1.clamp(1, MAX_SIDE));
        if fitted(real, self.client) != before {
            device.forget_what_was_told();
        }
    }

    /// A local viewport of one monitor in the device's framebuffer, or the whole desktop.
    pub(crate) fn set_region(&mut self, region: Option<Area>, device: &mut Screen) {
        if self.region != region {
            self.region = region;
            device.forget_what_was_told();
        }
    }

    #[must_use]
    pub fn size(&self, device: &Screen) -> (usize, usize) {
        self.shown
            .as_ref()
            .map_or((device.width(), device.height()), |shown| {
                (shown.screen.width(), shown.screen.height())
            })
    }

    /// The device pixel under the middle of the client's pixel (`x`, `y`), kept inside the screen.
    /// A client pixel at an edge gives the device pixel at that edge, so that a hot corner and an
    /// edge of the device stay in reach on a smaller picture (TRL-012).
    #[must_use]
    pub fn to_device(&self, (x, y): (usize, usize), device: &Screen) -> (usize, usize) {
        let (width, height) = self.size(device);
        let on = |at: usize, shown: usize, real: usize| {
            let at = at.min(shown - 1);
            if at == 0 {
                0
            } else if at == shown - 1 {
                real - 1
            } else {
                scaled(2 * at + 1, real, 2 * shown).min(real - 1)
            }
        };
        (
            self.source.x + on(x, width, self.source.width),
            self.source.y + on(y, height, self.source.height),
        )
    }

    #[must_use]
    pub fn has_changes(&self, device: &Screen) -> bool {
        device.has_changes()
            || self
                .shown
                .as_ref()
                .is_some_and(|shown| shown.screen.has_changes())
    }

    /// The screen to draw from with its changes: the device's own, or the smaller picture.
    pub fn take_changes<'a>(
        &'a mut self,
        device: &'a mut Screen,
        moves: Moves,
    ) -> (&'a Screen, Changes) {
        let changes = device.take_changes();
        if changes.resized {
            self.start_again(device);
        }
        let Some(Smaller {
            screen: shown,
            beside,
        }) = &mut self.shown
        else {
            return (device, changes);
        };
        let mut near = Vec::new();
        if !changes.resized {
            let new_places = changes.moved.iter().map(Moved::to);
            for area in changes.areas.iter().copied().chain(new_places) {
                shrink(device, self.source, area, shown);
            }
            if moves == Moves::Near {
                let on_device = changes.moved.iter();
                near.extend(on_device.filter_map(|one| beside.follow(one)));
            }
        }
        let changes = shown.take_changes_after(&near);
        for &area in &changes.areas {
            beside.drew(area);
        }
        (shown, changes)
    }

    fn start_again(&mut self, device: &Screen) {
        let all = whole(device);
        let source = self
            .region
            .and_then(|region| region.shared_with(all))
            .unwrap_or(all);
        self.source = source;
        let size = (source.width, source.height);
        self.shown = fitted(size, self.client)
            .or_else(|| (source != all).then_some(size))
            .and_then(|(width, height)| {
                let mut shown = Screen::new(width, height).ok()?;
                shrink(device, source, source, &mut shown);
                Some(Smaller {
                    screen: shown,
                    beside: Beside::none(source, (width, height)),
                })
            });
    }
}

fn whole(device: &Screen) -> Area {
    Area {
        x: 0,
        y: 0,
        width: device.width(),
        height: device.height(),
    }
}

/// Each pixel of `shown` is the mean of the device pixels it covers.
fn shrink(device: &Screen, source: Area, area: Area, shown: &mut Screen) {
    let Some(area) = area.shared_with(source) else {
        return;
    };
    let area = Area {
        x: area.x - source.x,
        y: area.y - source.y,
        ..area
    };
    let (real_width, real_height) = (source.width, source.height);
    let (width, height) = (shown.width(), shown.height());
    let left = scaled(area.x, width, real_width);
    let top = scaled(area.y, height, real_height);
    let right = (scaled(area.x + area.width, width, real_width) + 1).min(width);
    let bottom = (scaled(area.y + area.height, height, real_height) + 1).min(height);
    let part = Area {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    };
    let mut pixels = Vec::with_capacity(part.width * part.height * BYTES_PER_PIXEL);
    for y in top..bottom {
        let first_row = scaled(y, real_height, height);
        let rows = (scaled(y + 1, real_height, height).max(first_row + 1) - first_row)
            .min(real_height - first_row);
        let covered = Area {
            x: source.x,
            y: source.y + first_row,
            width: real_width,
            height: rows,
        };
        let Ok(covered) = device.rows(covered) else {
            return;
        };
        let covered: Vec<&[u8]> = covered.collect();
        for x in left..right {
            let first = scaled(x, real_width, width);
            let columns =
                (scaled(x + 1, real_width, width).max(first + 1) - first).min(real_width - first);
            pixels.extend_from_slice(&mean(&covered, first, columns));
        }
    }
    // Inside `shown`, and filled: this cannot fail.
    let _ = shown.write(part, &pixels);
}

fn mean(rows: &[&[u8]], first: usize, columns: usize) -> [u8; BYTES_PER_PIXEL] {
    let mut sums = [0usize; BYTES_PER_PIXEL];
    for row in rows {
        let (pixels, _) = row[first * BYTES_PER_PIXEL..(first + columns) * BYTES_PER_PIXEL]
            .as_chunks::<BYTES_PER_PIXEL>();
        for pixel in pixels {
            for (sum, part) in sums.iter_mut().zip(pixel) {
                *sum += usize::from(*part);
            }
        }
    }
    let count = (rows.len() * columns).max(1);
    sums.map(|sum| u8::try_from(sum / count).unwrap_or(u8::MAX))
}
