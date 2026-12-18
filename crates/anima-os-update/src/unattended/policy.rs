//! When the device may restart into a staged update by itself: the image's default, the owner's
//! switch for this device, and the daily window in the device's local time (AOS-016,
//! Decision 27). Pure: time and the local offset are parameters.
use serde::{Deserialize, Serialize};

const DAY: i64 = 86_400;

/// The daily window: a local start time and a length.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    /// `HH:MM`, 24-hour, local time.
    pub start: String,
    /// 1 to 1440; 1440 is always open.
    pub minutes: u16,
}

/// The policy that the image writes (`/etc/anima/unattended-update.json`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Image {
    pub enabled: bool,
    pub window: Window,
    /// Local ports of the remote sessions that hold an unattended restart (ROL-059).
    pub session_ports: Vec<u16>,
}

/// The owner's choice for this device, kept in `/persist`, so that it survives updates.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    pub schema: u32,
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<Window>,
}

/// The policy in force: the owner's choice over the image's default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    pub enabled: bool,
    pub window: Window,
    pub session_ports: Vec<u16>,
}

impl Policy {
    #[must_use]
    pub fn of(image: Image, owner: Option<Owner>) -> Self {
        let owner = owner.unwrap_or_default();
        Self {
            enabled: owner.enabled.unwrap_or(image.enabled),
            window: owner.window.unwrap_or(image.window),
            session_ports: image.session_ports,
        }
    }
}

/// Minutes after local midnight of `HH:MM`.
fn start_minute(start: &str) -> Option<u16> {
    let (hours, minutes) = start.split_once(':')?;
    let two_digits = |text: &str| text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit());
    if !two_digits(hours) || !two_digits(minutes) {
        return None;
    }
    let (hours, minutes): (u16, u16) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

#[must_use]
pub fn valid(window: &Window) -> bool {
    start_minute(&window.start).is_some() && (1..=1440).contains(&window.minutes)
}

/// Where `now` falls against the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// Inside the window, which closes at this Unix time.
    Open { closes_at: u64 },
    /// Outside; the window opens at this Unix time.
    Closed { opens_at: u64 },
}

/// The window at Unix time `now`, with the local offset in seconds east of UTC. An invalid
/// window is never open.
#[must_use]
pub fn moment(window: &Window, now: u64, offset: i32) -> Option<Moment> {
    let start = i64::from(start_minute(&window.start)?) * 60;
    let length = i64::from(window.minutes) * 60;
    if !(60..=DAY).contains(&length) {
        return None;
    }
    let now_signed = i64::try_from(now).ok()?;
    let local = (now_signed + i64::from(offset)).rem_euclid(DAY);
    let since_start = (local - start).rem_euclid(DAY);
    let at = |seconds: i64| u64::try_from(now_signed + seconds).ok();
    Some(if since_start < length {
        Moment::Open {
            closes_at: at(length - since_start)?,
        }
    } else {
        Moment::Closed {
            opens_at: at(DAY - since_start)?,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{Image, Moment, Owner, Policy, Window, moment, valid};
    use proptest::prelude::*;

    fn window(start: &str, minutes: u16) -> Window {
        Window {
            start: start.into(),
            minutes,
        }
    }

    // 2026-12-17T03:30:00Z
    const NIGHT: u64 = 1_797_478_200;

    #[test]
    fn the_window_is_open_from_its_start_for_its_length() {
        assert_eq!(
            moment(&window("03:00", 120), NIGHT, 0),
            Some(Moment::Open {
                closes_at: NIGHT + 90 * 60
            })
        );
        assert_eq!(
            moment(&window("04:00", 60), NIGHT, 0),
            Some(Moment::Closed {
                opens_at: NIGHT + 30 * 60
            })
        );
    }

    #[test]
    fn the_window_follows_the_local_time_of_the_device() {
        // 03:30 UTC is 19:30 the day before at UTC-8.
        let offset = -8 * 3600;
        assert!(matches!(
            moment(&window("03:00", 120), NIGHT, offset),
            Some(Moment::Closed { .. })
        ));
        assert!(matches!(
            moment(&window("19:00", 60), NIGHT, offset),
            Some(Moment::Open { .. })
        ));
    }

    #[test]
    fn a_window_across_midnight_is_open_on_both_sides() {
        let late = window("23:00", 300);
        assert!(matches!(moment(&late, NIGHT, 0), Some(Moment::Open { .. })));
        assert!(matches!(
            moment(&late, NIGHT - 4 * 3600, 0),
            Some(Moment::Open { .. })
        ));
        assert!(matches!(
            moment(&late, NIGHT + 3600, 0),
            Some(Moment::Closed { .. })
        ));
    }

    #[test]
    fn an_invalid_window_is_never_open() {
        for (start, minutes) in [
            ("3:00", 60),
            ("24:00", 60),
            ("03:60", 60),
            ("03:00", 0),
            ("03:00", 1441),
            ("ab:cd", 60),
        ] {
            assert!(!valid(&window(start, minutes)), "{start} {minutes}");
            assert_eq!(moment(&window(start, minutes), NIGHT, 0), None);
        }
    }

    #[test]
    fn the_owner_choice_wins_over_the_image_default() {
        let image = Image {
            enabled: true,
            window: window("03:00", 120),
            session_ports: vec![22],
        };
        let off = Owner {
            schema: 1,
            enabled: Some(false),
            window: None,
        };
        let policy = Policy::of(image.clone(), Some(off));
        assert!(!policy.enabled);
        assert_eq!(policy.window, image.window);
        assert!(Policy::of(image, None).enabled);
    }

    proptest! {
        #[test]
        fn each_moment_is_bounded_by_one_day(
            now in 0u64..4_000_000_000,
            offset in -50_400i32..=50_400,
            hour in 0u16..24, minute in 0u16..60, minutes in 1u16..=1440,
        ) {
            let window = window(&format!("{hour:02}:{minute:02}"), minutes);
            match moment(&window, now, offset).expect("valid window") {
                Moment::Open { closes_at } => {
                    prop_assert!(closes_at > now && closes_at <= now + u64::from(minutes) * 60);
                }
                Moment::Closed { opens_at } => {
                    prop_assert!(opens_at > now && opens_at <= now + 86_400);
                    let opened = moment(&window, opens_at, offset);
                    prop_assert!(matches!(opened, Some(Moment::Open { .. })), "{:?}", opened);
                }
            }
        }
    }
}
