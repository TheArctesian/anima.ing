//! `Device.work` (K1, USE-004, ROU-006, R-NEW-w5workread): what the hub holds of one machine's work state.

use async_graphql::SimpleObject;
use chrono::{DateTime, Utc};
use daemon_core::wire::Switch;

use super::super::Machine;

/// The work state of one device's daemon for this hub, at one instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, SimpleObject)]
pub struct DeviceWork {
    on_at_machine: bool,
    on_in_hub: bool,
    held_off_until: Option<DateTime<Utc>>,
    excluded: bool,
}

impl DeviceWork {
    /// A hold whose end is not after `now` is over, so it reads as none.
    #[must_use]
    pub fn of(machine: &Machine, now: DateTime<Utc>) -> Self {
        Self {
            on_at_machine: machine.switch == Switch::On,
            on_in_hub: !machine.off_by_operator,
            held_off_until: machine.off_until.filter(|until| now < *until),
            excluded: machine.excluded,
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, TimeZone};

    use super::*;
    use crate::ids::DeviceId;

    fn machine() -> Machine {
        Machine {
            device: DeviceId::from(uuid::Uuid::nil()),
            switch: Switch::On,
            unclean: false,
            off_by_operator: false,
            off_until: None,
            first_on_at: None,
            excluded: false,
        }
    }

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 5, 12, 0, 0).unwrap()
    }

    #[test]
    fn separates_the_operator_switch_from_the_hold() {
        let held = Machine {
            off_until: Some(now() + Duration::minutes(20)),
            ..machine()
        };
        let work = DeviceWork::of(&held, now());
        assert!(work.on_in_hub);
        assert_eq!(work.held_off_until, Some(now() + Duration::minutes(20)));

        let off = Machine {
            off_by_operator: true,
            ..machine()
        };
        let work = DeviceWork::of(&off, now());
        assert!(!work.on_in_hub);
        assert_eq!(work.held_off_until, None);
    }

    #[test]
    fn a_hold_that_ended_reads_as_none() {
        let ended = Machine {
            off_until: Some(now()),
            ..machine()
        };
        assert_eq!(DeviceWork::of(&ended, now()).held_off_until, None);
    }

    #[test]
    fn shows_the_hub_switch_while_the_machine_is_off() {
        let both = Machine {
            switch: Switch::Off,
            off_by_operator: true,
            excluded: true,
            ..machine()
        };
        let work = DeviceWork::of(&both, now());
        assert!(!work.on_at_machine);
        assert!(!work.on_in_hub);
        assert!(work.excluded);
    }
}
