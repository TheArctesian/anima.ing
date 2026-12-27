//! The device of the measurement: a desk with a window that is where the last pointer was, and the number of that
//! pointer in the corner.

use std::time::Duration;

use anima_gateway::screen::{Area, Screen};
use anima_gateway::view::{Moves, View};
use tokio::time::sleep;

use crate::drawn::Drawn;
use crate::screen::whole;
use crate::session::device::{ASKED_FOR_ALL, Device, Tell};
use crate::vnc::rfb;

pub(super) const WIDTH: usize = 1920;
pub(super) const HEIGHT: usize = 1080;
const ALL: Area = Area {
    x: 0,
    y: 0,
    width: WIDTH,
    height: HEIGHT,
};
const WINDOW: (usize, usize) = (900, 640);
/// The number is at the top left, one square for each bit.
const SQUARE: usize = 32;
const BITS: usize = 10;

/// The screen of the device.
struct Desk {
    background: Vec<u8>,
    window: Vec<u8>,
    shown: Vec<u8>,
    at: usize,
}

/// Lines of dark marks on a light page, as text is, in blocks that differ.
fn page(width: usize, height: usize, paper: [u8; 3], ink: [u8; 3]) -> Vec<u8> {
    let mut state = 0x9e37_79b9_u32;
    let mut rgb = Vec::with_capacity(width * height * 3);
    for y in 0..height {
        let line = y % 20 < 11;
        for x in 0..width {
            if x % 2 == 0 {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
            }
            let word = (x / 48 + y / 20 * 7) % 5 != 0;
            let marked = line && word && state & 0x300 == 0;
            rgb.extend(if marked { ink } else { paper });
        }
    }
    rgb
}

impl Desk {
    fn new() -> Self {
        let background = page(WIDTH, HEIGHT, [32, 40, 58], [120, 140, 170]);
        let mut desk = Self {
            window: page(WINDOW.0, WINDOW.1, [246, 246, 242], [30, 30, 34]),
            shown: background.clone(),
            background,
            at: 0,
        };
        desk.follow(0);
        desk
    }

    /// Copies `picture`, which is `width` pixels wide, to the screen with its corner at `to`.
    fn put(&mut self, picture: &[u8], width: usize, to: (usize, usize)) {
        for (row, pixels) in picture.chunks_exact(width * 3).enumerate() {
            let at = ((to.1 + row) * WIDTH + to.0) * 3;
            self.shown[at..at + pixels.len()].copy_from_slice(pixels);
        }
    }

    /// Shows the pointer with this number; the areas that changed.
    fn follow(&mut self, number: usize) -> [Area; 2] {
        // To the right and back, 12 pixels each time.
        let step = number % 150;
        let left = 60 + 12 * step.min(150 - step);
        let changed = Area {
            x: left.min(self.at),
            y: 200,
            width: WINDOW.0 + left.abs_diff(self.at),
            height: WINDOW.1,
        };
        for y in changed.y..changed.y + changed.height {
            let row = (y * WIDTH + changed.x) * 3..(y * WIDTH + changed.x + changed.width) * 3;
            self.shown[row.clone()].copy_from_slice(&self.background[row]);
        }
        let window = std::mem::take(&mut self.window);
        self.put(&window, WINDOW.0, (left, changed.y));
        self.window = window;
        self.at = left;
        let line: Vec<u8> = (0..SQUARE * BITS)
            .flat_map(|x| {
                [if number >> (x / SQUARE) & 1 == 1 {
                    235
                } else {
                    20
                }; 3]
            })
            .collect();
        self.put(&line.repeat(SQUARE), SQUARE * BITS, (0, 0));
        let squares = Area {
            x: 0,
            y: 0,
            width: SQUARE * BITS,
            height: SQUARE,
        };
        [squares, changed]
    }

    fn update(&self, areas: &[Area]) -> Vec<u8> {
        let rects: Vec<_> = areas
            .iter()
            .map(|area| {
                let rows = (area.y..area.y + area.height).map(|y| (y * WIDTH + area.x) * 3);
                let rgb: Vec<u8> = rows
                    .flat_map(|start| &self.shown[start..start + area.width * 3])
                    .copied()
                    .collect();
                rfb::raw(*area, &rgb)
            })
            .collect();
        rfb::update(&rects)
    }
}

/// The number that the client shows, in a picture that may be smaller than the screen.
pub(super) fn number_on(client: &Drawn) -> usize {
    let on_client = |at: usize| (at * SQUARE + SQUARE / 2) * client.width / WIDTH;
    (0..BITS)
        .filter(|bit| {
            let middle = on_client(0) * client.width + on_client(*bit);
            client.rgb[middle * 3 + 1] > 128
        })
        .map(|bit| 1 << bit)
        .sum()
}

/// The pointer is this many pixels of the device farther for each number, so that a smaller view keeps the numbers apart.
const APART: usize = 2;

/// Where a client with a view of this `width` holds the pointer to tell the device the `number`.
pub(super) fn pointer_of(number: usize, width: usize) -> usize {
    (2 * number * APART + APART) * width / (2 * WIDTH)
}

/// What a client with a view of this size shows when the device shows the pointer with this `number`.
pub(super) fn picture_at(number: usize, view: (usize, usize)) -> Vec<u8> {
    let mut desk = Desk::new();
    desk.follow(number);
    let mut device = Screen::new(WIDTH, HEIGHT).expect("a valid size");
    device.write(ALL, &desk.shown).expect("inside");
    let mut view = View::new(&device, view);
    let (shown, _) = view.take_changes(&mut device, Moves::Exact);
    whole(shown)
}

/// The device sends a change when the gateway asked for one, as a VNC server does.
/// Gives the device when it has shown the `last` one.
pub(super) async fn follow_the_pointer(device: Device, last: usize) -> Device {
    let mut desk = Desk::new();
    let count = |note: &str| device.asked().iter().filter(|asked| *asked == note).count();
    let resized = rfb::update(&[rfb::desktop_size(WIDTH, HEIGHT)]);
    let whole = count(ASKED_FOR_ALL);
    device.tell.send(Tell::Bytes(resized)).await.expect("told");
    while count(ASKED_FOR_ALL) == whole {
        sleep(Duration::from_millis(2)).await;
    }
    let mut answered = device.asked().len();
    let first = Tell::Bytes(desk.update(&[ALL]));
    device.tell.send(first).await.expect("told");
    let mut shown = 0;
    while shown != last {
        sleep(Duration::from_millis(2)).await;
        let asked = device.asked().len();
        let heard = device.heard();
        let number = heard.last().and_then(|note| {
            let mut words = note.split(' ');
            (words.next() == Some("pointer")).then(|| words.next()?.parse::<usize>().ok())?
        });
        let number = number.map(|place| place / APART);
        let Some(number) = number.filter(|number| *number != shown && asked > answered) else {
            continue;
        };
        answered = asked;
        shown = number;
        let areas = desk.follow(number);
        let change = Tell::Bytes(desk.update(&areas));
        device.tell.send(change).await.expect("told");
    }
    device
}
