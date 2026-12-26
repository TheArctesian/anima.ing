use anima_gateway::frames::Formats;
use anima_gateway::screen::{Area, BYTES_PER_PIXEL, MOST_MOVES, Screen};

use crate::drawn::Drawn;
use crate::frames::send;
use crate::screen::whole;

const WIDTH: usize = 200;

fn page(rows: usize) -> Vec<u8> {
    (0..rows)
        .flat_map(|row| {
            let colour = [row.to_le_bytes()[0], row.to_le_bytes()[1], 90];
            (0..WIDTH).flat_map(move |x| {
                if x % 3 == 0 {
                    colour
                } else {
                    [x.to_le_bytes()[0], 0, 0]
                }
            })
        })
        .collect()
}

fn showing(height: usize) -> (Screen, Drawn, Area) {
    let area = Area {
        x: 0,
        y: 0,
        width: WIDTH,
        height,
    };
    let mut screen = Screen::new(WIDTH, height).expect("a valid size");
    screen.write(area, &page(height)).expect("inside");
    let mut client = Drawn::default();
    send(&mut screen, &mut client, Formats::default());
    (screen, client.counted_from_here(), area)
}

fn scrolled_to(first: usize, area: Area) -> Vec<u8> {
    let row_bytes = WIDTH * BYTES_PER_PIXEL;
    page(first + area.height)[first * row_bytes..].to_vec()
}

#[test]
fn a_scrolled_page_is_one_move() {
    let (mut screen, _, area) = showing(96);
    screen.write(area, &scrolled_to(8, area)).expect("inside");
    let moved = screen.take_changes().moved;
    assert_eq!(moved.len(), 1);
    assert_eq!(
        (moved[0].from.y, moved[0].y, moved[0].from.height),
        (8, 0, 88)
    );
}

#[test]
fn a_few_scrolled_rows_are_sent_and_not_moved() {
    let (mut screen, mut client, area) = showing(32);
    screen.write(area, &scrolled_to(8, area)).expect("inside");
    let changes = screen.take_changes();
    assert_eq!(changes.moved, []);
    client.receive(
        &anima_gateway::frames::frame(&screen, &changes, Formats::default()).expect("a frame"),
    );
    assert_eq!(client.rgb, whole(&screen));
}

#[test]
fn rows_that_only_look_scrolled_in_places_are_not_moved() {
    let (mut screen, _, area) = showing(96);
    let row_bytes = WIDTH * BYTES_PER_PIXEL;
    let old = page(96);
    let mut new = scrolled_to(1000, area);
    for row in [24, 48, 72] {
        let from = (row + 5) * row_bytes;
        new[row * row_bytes..(row + 1) * row_bytes].copy_from_slice(&old[from..from + row_bytes]);
    }
    screen.write(area, &new).expect("inside");
    assert_eq!(screen.take_changes().moved, []);
    assert_eq!(whole(&screen), new);
}

#[test]
fn a_move_to_the_same_place_or_of_nothing_tells_the_client_nothing() {
    let (mut screen, _, area) = showing(96);
    screen.move_area(area, 0, 0).expect("inside");
    screen
        .move_area(Area { height: 0, ..area }, 0, 10)
        .expect("inside");
    let changes = screen.take_changes();
    assert_eq!((changes.moved, changes.areas), (vec![], vec![]));
}

#[test]
fn a_flood_of_small_moves_does_not_cost_more_than_sending_the_pixels() {
    let (mut screen, mut client, _) = showing(96);
    for step in 0..2000 {
        let from = Area {
            x: step % 190,
            y: step % 90,
            width: 1,
            height: 1,
        };
        screen
            .move_area(from, from.x + 3, from.y + 2)
            .expect("inside");
    }
    send(&mut screen, &mut client, Formats::default());
    let copies = client
        .opcodes
        .iter()
        .filter(|opcode| *opcode == "copy")
        .count();
    assert!(copies <= MOST_MOVES, "{copies} moves");
    assert_eq!(client.rgb, whole(&screen));
    // The moves told are about 3 kB; the rest is the pixels of a small part of the screen.
    assert!(
        client.wire_bytes <= 10_000,
        "{} bytes for 24000 from the device",
        client.wire_bytes
    );
}

/// Marks on paper as lines of text are, with every line different.
fn text(width: usize, height: usize, seed: u32) -> Vec<u8> {
    let mut state = seed;
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            if x % 2 == 0 {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
            }
            let word = (x / 48 + y / 20 * 7) % 5 != 0;
            [if y % 20 < 11 && word && state & 0x300 == 0 {
                30
            } else {
                240
            }; 3]
        })
        .collect()
}

/// A desk with a window whose corner is at `at`.
pub(crate) fn desk((x, y): (usize, usize)) -> Vec<u8> {
    let mut desk: Vec<u8> = text(DESK.0, DESK.1, 1)
        .iter()
        .map(|part| part / 2)
        .collect();
    let window = text(WINDOW.0, WINDOW.1, 2);
    let (rows, _) = window.as_chunks::<{ WINDOW.0 * BYTES_PER_PIXEL }>();
    for (row, pixels) in rows.iter().enumerate() {
        let start = ((y + row) * DESK.0 + x) * BYTES_PER_PIXEL;
        desk[start..start + pixels.len()].copy_from_slice(pixels);
    }
    desk
}

pub(crate) const DESK: (usize, usize) = (800, 600);
pub(crate) const WINDOW: (usize, usize) = (400, 300);

#[test]
fn drs_005_a_dragged_window_is_moved_and_only_what_it_uncovers_is_sent() {
    let all = Area {
        x: 0,
        y: 0,
        width: DESK.0,
        height: DESK.1,
    };
    let mut screen = Screen::new(DESK.0, DESK.1).expect("a valid size");
    screen.write(all, &desk((100, 100))).expect("inside");
    let mut client = Drawn::default();
    send(&mut screen, &mut client, Formats::default());
    // The device drew two steps before a frame may go: the client sees only the second one.
    for to in [(150, 111), (237, 164)] {
        screen.write(all, &desk(to)).expect("inside");
    }
    let changes = screen.take_changes();
    let largest = changes.moved.iter().max_by_key(|moved| moved.from.width);
    let largest = largest.expect("a move");
    assert_eq!(
        (largest.x - largest.from.x, largest.y - largest.from.y),
        (137, 64)
    );
    assert!(largest.from.width >= WINDOW.0 && largest.from.height >= WINDOW.1);
    let sent: usize = changes
        .areas
        .iter()
        .map(|area| area.width * area.height)
        .sum();
    let uncovered = WINDOW.0 * WINDOW.1 - (WINDOW.0 - 137) * (WINDOW.1 - 64);
    assert!(sent <= uncovered * 3 / 2, "{sent} pixels for {uncovered}");
    client.receive(
        &anima_gateway::frames::frame(&screen, &changes, Formats::default()).expect("a frame"),
    );
    assert!(client.rgb == whole(&screen), "the client shows the screen");
}
