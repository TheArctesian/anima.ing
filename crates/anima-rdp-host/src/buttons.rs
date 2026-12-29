//! The mouse buttons of one RDP session as Quartz mouse events. macOS counts no clicks for the
//! events that a program posts, so the host counts them (TRL-034). This module makes no macOS call.

use std::time::{Duration, Instant};

/// The Quartz numbers of the buttons. The side buttons are back and forward (TRL-035).
pub const LEFT: u32 = 0;
pub const RIGHT: u32 = 1;
pub const MIDDLE: u32 = 2;
pub const BACK: u32 = 3;
pub const FORWARD: u32 = 4;
const COUNT: usize = 5;

/// The longest time from a press to the next click of the same button.
const INTERVAL: Duration = Duration::from_millis(500);
/// The largest distance in points from a press to the next click of the same button.
const RADIUS: f64 = 5.0;
/// A triple click is the highest count. A fourth fast press is a triple click again.
const MOST: i64 = 3;

/// The Quartz event types (`CGEventType`) of a press, a release and a drag: of the left button,
/// of the right button, and of each other button.
const PRESS: [u32; 3] = [1, 3, 25];
const RELEASE: [u32; 3] = [2, 4, 26];
const DRAG: [u32; 3] = [6, 7, 27];
const MOVE: u32 = 5;

/// A Quartz mouse event for the bridge. A click state of 0 keeps the value that Quartz gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub kind: u32,
    pub button: u32,
    pub clicks: i64,
}

#[derive(Clone, Copy)]
struct Press {
    button: u32,
    point: (f64, f64),
    at: Instant,
    clicks: i64,
}

impl Press {
    fn continued_by(&self, button: u32, point: (f64, f64), at: Instant) -> bool {
        let distance = (point.0 - self.point.0).hypot(point.1 - self.point.1);
        button == self.button
            && distance <= RADIUS
            && at
                .checked_duration_since(self.at)
                .is_some_and(|gap| gap <= INTERVAL)
    }
}

/// The buttons that one session holds down, and its last press.
#[derive(Default)]
pub struct Buttons {
    /// The click state of each held button. Its release gives the same value.
    held: [Option<i64>; COUNT],
    last: Option<Press>,
}

fn class(button: u32) -> usize {
    match button {
        LEFT => 0,
        RIGHT => 1,
        _ => 2,
    }
}

fn slot(button: u32) -> Option<usize> {
    usize::try_from(button).ok().filter(|index| *index < COUNT)
}

impl Buttons {
    /// The press of a button at a point in points, at a time. No event for an unknown button.
    pub fn press(&mut self, button: u32, point: (f64, f64), at: Instant) -> Option<Event> {
        let index = slot(button)?;
        let clicks = match self.last {
            Some(last) if last.continued_by(button, point, at) => (last.clicks + 1).min(MOST),
            _ => 1,
        };
        self.held[index] = Some(clicks);
        self.last = Some(Press {
            button,
            point,
            at,
            clicks,
        });
        Some(Event {
            kind: PRESS[class(button)],
            button,
            clicks,
        })
    }

    /// The release of a button, with the click state of its press.
    pub fn release(&mut self, button: u32) -> Option<Event> {
        let index = slot(button)?;
        let clicks = self.held[index].take().unwrap_or(1);
        Some(Event {
            kind: RELEASE[class(button)],
            button,
            clicks,
        })
    }

    /// A move of the pointer: the drag of the lowest held button, else a plain move.
    pub fn moved(&self) -> Event {
        let held = (LEFT..).zip(self.held).find(|(_, clicks)| clicks.is_some());
        match held {
            Some((button, _)) => Event {
                kind: DRAG[class(button)],
                button,
                clicks: 0,
            },
            None => Event {
                kind: MOVE,
                button: LEFT,
                clicks: 0,
            },
        }
    }

    /// The release of each held button, for the end of a session.
    pub fn release_all(&mut self) -> Vec<Event> {
        let held: Vec<u32> = (LEFT..)
            .zip(self.held)
            .filter_map(|(button, clicks)| clicks.map(|_| button))
            .collect();
        held.into_iter()
            .filter_map(|button| self.release(button))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: (f64, f64) = (100.0, 200.0);

    fn after(start: Instant, milliseconds: u64) -> Instant {
        start + Duration::from_millis(milliseconds)
    }

    /// The click states of the press and the release of one click.
    fn click(buttons: &mut Buttons, button: u32, point: (f64, f64), at: Instant) -> Vec<i64> {
        let down = buttons.press(button, point, at);
        let up = buttons.release(button);
        [down, up]
            .into_iter()
            .flatten()
            .map(|event| event.clicks)
            .collect()
    }

    #[test]
    fn fast_presses_at_one_point_count_up_to_a_triple_click() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        let counts: Vec<Vec<i64>> = [0, 300, 600, 900]
            .into_iter()
            .map(|milliseconds| click(&mut buttons, LEFT, AT, after(start, milliseconds)))
            .collect();
        assert_eq!(counts, [[1, 1], [2, 2], [3, 3], [3, 3]]);
    }

    #[test]
    fn a_slow_press_starts_a_new_click() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        click(&mut buttons, LEFT, AT, start);
        assert_eq!(click(&mut buttons, LEFT, AT, after(start, 600)), [1, 1]);
        assert_eq!(click(&mut buttons, LEFT, AT, after(start, 1100)), [2, 2]);
    }

    #[test]
    fn a_press_more_than_five_points_away_starts_a_new_click() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        click(&mut buttons, LEFT, AT, start);
        let far = (AT.0 + 6.0, AT.1);
        assert_eq!(click(&mut buttons, LEFT, far, after(start, 300)), [1, 1]);
        let near = (far.0 + 3.0, far.1 + 4.0);
        assert_eq!(click(&mut buttons, LEFT, near, after(start, 600)), [2, 2]);
    }

    #[test]
    fn a_press_of_a_different_button_starts_a_new_click() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        click(&mut buttons, LEFT, AT, start);
        assert_eq!(click(&mut buttons, RIGHT, AT, after(start, 300)), [1, 1]);
        assert_eq!(click(&mut buttons, LEFT, AT, after(start, 400)), [1, 1]);
    }

    #[test]
    fn a_release_keeps_the_count_of_its_own_press() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        click(&mut buttons, LEFT, AT, start);
        buttons.press(LEFT, AT, after(start, 300));
        buttons.press(RIGHT, AT, after(start, 350));
        assert_eq!(buttons.release(LEFT).map(|event| event.clicks), Some(2));
        assert_eq!(buttons.release(RIGHT).map(|event| event.clicks), Some(1));
    }

    #[test]
    fn side_buttons_press_drag_and_release_as_other_mouse_buttons() {
        let event = |kind, button, clicks| Event {
            kind,
            button,
            clicks,
        };
        let mut buttons = Buttons::default();
        for button in [BACK, FORWARD] {
            let pressed = buttons.press(button, AT, Instant::now());
            assert_eq!(pressed, Some(event(25, button, 1)));
            assert_eq!(buttons.moved(), event(27, button, 0));
            assert_eq!(buttons.release(button), Some(event(26, button, 1)));
            assert_eq!(buttons.moved(), event(5, LEFT, 0));
        }
    }

    #[test]
    fn the_end_of_a_session_releases_each_held_button() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        for button in [FORWARD, LEFT, BACK] {
            buttons.press(button, AT, start);
        }
        let released: Vec<(u32, u32)> = buttons
            .release_all()
            .into_iter()
            .map(|event| (event.kind, event.button))
            .collect();
        assert_eq!(released, [(2, LEFT), (26, BACK), (26, FORWARD)]);
        assert_eq!(buttons.release_all(), Vec::<Event>::new());
    }

    #[test]
    fn an_unknown_button_gives_no_event() {
        let mut buttons = Buttons::default();
        assert_eq!(buttons.press(5, AT, Instant::now()), None);
        assert_eq!(buttons.release(5), None);
    }
}
