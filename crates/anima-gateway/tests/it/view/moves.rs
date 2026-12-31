use anima_gateway::frames::{Formats, frame};
use anima_gateway::screen::{Area, BYTES_PER_PIXEL, Screen};
use anima_gateway::view::{Moves, View};

use super::{RED, send, two_halves};
use crate::drawn::Drawn;
use crate::screen::moves::{DESK, WINDOW, desk};
use crate::screen::whole;

#[test]
fn moved_pixels_reach_a_smaller_picture_too() {
    let mut device = two_halves();
    let mut view = View::new(&device, (200, 100));
    let mut client = Drawn::default();
    send(&mut view, &mut device, &mut client);
    device
        .move_area(
            Area {
                x: 0,
                y: 0,
                width: 200,
                height: 200,
            },
            200,
            0,
        )
        .expect("inside");
    send(&mut view, &mut device, &mut client);
    assert_eq!(client.rgb, RED.repeat(200 * 100));
}

/// How much `picture` differs from `right` in `area` when `right` is moved by some pixels; each is `width` wide.
fn difference(
    (picture, right, width): (&[u8], &[u8], usize),
    area: Area,
    (across, down): (isize, isize),
) -> usize {
    let row = |rgb: &[u8], x: usize, y: usize| {
        let first = (y * width + x) * BYTES_PER_PIXEL;
        rgb[first..first + area.width * BYTES_PER_PIXEL].to_vec()
    };
    (area.y..area.y + area.height)
        .map(|y| {
            let moved = row(
                right,
                area.x.saturating_add_signed(across),
                y.saturating_add_signed(down),
            );
            let shown = row(picture, area.x, y);
            let differences = shown.iter().zip(&moved).map(|(a, b)| a.abs_diff(*b));
            differences.map(usize::from).sum::<usize>()
        })
        .sum()
}

#[test]
fn drs_005_a_window_that_moves_in_a_smaller_picture_is_copied_near_its_place() {
    let all = Area {
        x: 0,
        y: 0,
        width: DESK.0,
        height: DESK.1,
    };
    let mut device = Screen::new(DESK.0, DESK.1).expect("a valid size");
    device.write(all, &desk((100, 100))).expect("inside");
    let mut view = View::new(&device, (566, 425));
    let mut client = Drawn::default();
    send(&mut view, &mut device, &mut client);
    // Steps that are no whole number of pixels in the picture, so that rounding would add up.
    for step in 1..=20 {
        let to = (100 + 11 * step, 100 + 5 * step);
        device.write(all, &desk(to)).expect("inside");
        let (shown, changes) = view.take_changes(&mut device, Moves::Near);
        assert!(changes.moved.iter().any(|moved| moved.near));
        let sent: usize = changes
            .areas
            .iter()
            .map(|area| area.width * area.height)
            .sum();
        assert!(sent < 566 * 425 / 8, "{sent} pixels in step {step}");
        client.receive(&frame(shown, &changes, Formats::default()).expect("a frame"));
        let place = |at: usize| at * 566 / DESK.0;
        let inside = Area {
            x: place(to.0) + 4,
            y: place(to.1) + 4,
            width: place(WINDOW.0) - 8,
            height: place(WINDOW.1) - 8,
        };
        let right = whole(shown);
        let beside = |by| difference((&client.rgb, &right, 566), inside, by);
        let in_place = beside((0, 0));
        for by in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
            let other = beside(by);
            assert!(
                in_place < other,
                "step {step}: {in_place}, {other} at {by:?}"
            );
        }
    }
}
