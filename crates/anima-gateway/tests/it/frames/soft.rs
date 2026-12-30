//! Which parts of the client's picture are not sharp (DRS-006).

use std::time::Duration;

use anima_gateway::frames::Soft;
use anima_gateway::screen::{Area, Moved};

const fn ms(count: u64) -> Duration {
    Duration::from_millis(count)
}

const fn area(x: usize, y: usize, width: usize, height: usize) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}

fn all_still(soft: &mut Soft, now: Duration) -> Vec<Area> {
    std::iter::from_fn(|| soft.next_still(now)).collect()
}

#[test]
fn drs_006_a_part_of_video_is_due_300_ms_after_its_last_change_and_once() {
    let mut soft = Soft::none(200, 100);
    assert_eq!(soft.due(), None);
    soft.drew(area(0, 0, 200, 100), ms(1_000));
    soft.drew(area(10, 10, 5, 5), ms(1_200));
    assert_eq!(soft.due(), Some(ms(1_300)));
    assert_eq!(soft.next_still(ms(1_299)), None);
    let still = all_still(&mut soft, ms(1_300));
    let pixels: usize = still.iter().map(|part| part.width * part.height).sum();
    assert_eq!(pixels, 200 * 100 - 32 * 32, "all but the tile that moved");
    assert_eq!(soft.due(), Some(ms(1_500)));
    assert_eq!(
        all_still(&mut soft, ms(1_500)),
        [area(0, 0, 32, 32)],
        "the moved tile alone"
    );
    assert_eq!(soft.due(), None);
}

#[test]
fn drs_006_soft_pixels_that_move_are_soft_in_their_new_place() {
    let moved = Moved {
        from: area(0, 0, 32, 32),
        x: 128,
        y: 0,
        near: false,
    };
    let mut soft = Soft::none(256, 32);
    soft.moved(&moved, ms(5));
    assert_eq!(soft.due(), None, "sharp pixels stay sharp");
    soft.drew(area(0, 0, 32, 32), ms(10));
    soft.moved(&moved, ms(20));
    assert_eq!(
        all_still(&mut soft, ms(1_000)),
        [area(0, 0, 32, 32), area(128, 0, 32, 32)]
    );
}
