//! The work state of each machine for `Device.work` (K1, USE-004, ROU-006, R-NEW-w5workread): this
//! domain fills the port of `devices` at wiring.

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use daemon_core::wire::Switch;
use sqlx::PgPool;

use super::{Machine, machines};
use crate::{
    clock::Clock,
    fleet::devices::{DeviceWork, WorkStates, WorkUnreadable},
    ids::DeviceId,
};

/// Reads the `machines` rows of the work route, once for each batch of devices.
pub struct MachineWork {
    db: PgPool,
    clock: Arc<dyn Clock>,
}

impl MachineWork {
    #[must_use]
    pub fn new(db: PgPool, clock: Arc<dyn Clock>) -> Self {
        Self { db, clock }
    }
}

#[async_trait]
impl WorkStates for MachineWork {
    async fn work_of(
        &self,
        devices: &[DeviceId],
    ) -> Result<HashMap<DeviceId, DeviceWork>, WorkUnreadable> {
        let now = self.clock.now();
        let mut held = machines(&self.db)
            .await
            .map_err(|error| WorkUnreadable(Arc::new(error)))?;
        Ok(devices
            .iter()
            .filter_map(|device| Some((*device, of(&held.remove(device)?, now))))
            .collect())
    }
}

/// A hold whose end is not after `now` is over, so it reads as none.
fn of(machine: &Machine, now: DateTime<Utc>) -> DeviceWork {
    DeviceWork {
        on_at_machine: machine.switch == Switch::On,
        on_in_hub: !machine.off_by_operator,
        held_off_until: machine.off_until.filter(|until| now < *until),
        excluded: machine.excluded,
    }
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, TimeZone};

    use super::*;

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
        let work = of(&held, now());
        assert!(work.on_in_hub);
        assert_eq!(work.held_off_until, Some(now() + Duration::minutes(20)));

        let off = Machine {
            off_by_operator: true,
            ..machine()
        };
        let work = of(&off, now());
        assert!(!work.on_in_hub);
        assert_eq!(work.held_off_until, None);
    }

    #[test]
    fn a_hold_that_ended_reads_as_none() {
        let ended = Machine {
            off_until: Some(now()),
            ..machine()
        };
        assert_eq!(of(&ended, now()).held_off_until, None);
    }

    #[test]
    fn shows_the_hub_switch_while_the_machine_is_off() {
        let both = Machine {
            switch: Switch::Off,
            off_by_operator: true,
            excluded: true,
            ..machine()
        };
        let work = of(&both, now());
        assert!(!work.on_at_machine);
        assert!(!work.on_in_hub);
        assert!(work.excluded);
    }
}
