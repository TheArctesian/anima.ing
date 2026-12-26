//! The hub's side of the control stream (K4 Section 15.2).

use std::time::Duration;

use session_relay::control::{FromDevice, FromHub, HERE, LineError, Lines, write_here, write_line};
use tokio::{
    io::{ReadHalf, WriteHalf},
    time::{Instant, Interval, MissedTickBehavior, interval_at, timeout},
};

use crate::fleet::targets::Reached;

/// The longest that one line may take to leave: well inside `endSession`'s wait for the tunnel (D-10).
const WRITE_WAIT: Duration = Duration::from_secs(2);

pub(super) struct Control {
    from_device: Lines<ReadHalf<Reached>>,
    to_device: WriteHalf<Reached>,
    here: Interval,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Lost {
    #[error("the shown device closed the control stream")]
    Closed,
    #[error("the shown device does not read the control stream")]
    Stalled,
    #[error(transparent)]
    Line(#[from] LineError),
}

impl Control {
    pub(super) fn new(reached: Reached) -> Self {
        let (from, to_device) = tokio::io::split(reached);
        let mut here = interval_at(Instant::now() + HERE, HERE);
        here.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Self {
            from_device: Lines::new(from),
            to_device,
            here,
        }
    }

    /// The device's next line. Cancel safe: what it writes meanwhile is one byte.
    ///
    /// # Errors
    /// The device is gone, or its line does not read.
    pub(super) async fn next(&mut self) -> Result<FromDevice, Lost> {
        loop {
            tokio::select! {
                line = self.from_device.next() => return line?.ok_or(Lost::Closed),
                _ = self.here.tick() => written(write_here(&mut self.to_device)).await?,
            }
        }
    }

    /// Not cancel safe: a line that is cut ends the stream.
    ///
    /// # Errors
    /// The device is gone.
    pub(super) async fn tell(&mut self, line: &FromHub) -> Result<(), Lost> {
        written(write_line(&mut self.to_device, line)).await
    }
}

async fn written(writing: impl Future<Output = Result<(), LineError>>) -> Result<(), Lost> {
    timeout(WRITE_WAIT, writing)
        .await
        .map_err(|_| Lost::Stalled)??;
    Ok(())
}
