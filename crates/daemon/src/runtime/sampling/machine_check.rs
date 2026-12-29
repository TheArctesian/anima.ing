//! The cadence of the checks of this machine (AOS-048, K8 Section 4 `machineCheck`): one minute
//! after the start, so that its services are up, and then each 10 minutes. A read that fails sends
//! nothing: the report before stays, with its own time, and the hub marks it as out of date after
//! 30 minutes.

use std::{path::Path, time::Duration};

use tokio::{
    sync::mpsc,
    time::{Instant, MissedTickBehavior, interval_at},
};

use crate::{push::Event, readers::machine_check};

/// The socket of the image (`os/modules/machine-check.nix`).
const SOCKET: &str = "/run/anima-machine-check.sock";

const FIRST_AFTER: Duration = Duration::from_mins(1);
const EVERY: Duration = Duration::from_mins(10);

/// Reads the checks and hands each report to the pusher, until the pusher stops.
pub(in crate::runtime) async fn send_reports(events: mpsc::Sender<Event>) {
    let mut ticks = interval_at(Instant::now() + FIRST_AFTER, EVERY);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        ticks.tick().await;
        match machine_check::read(Path::new(SOCKET), chrono::Utc::now()).await {
            Ok(report) => {
                if events.send(Event::MachineCheck(report)).await.is_err() {
                    return;
                }
            }
            Err(error) => crate::report::machine_check_unreadable(&error),
        }
    }
}
