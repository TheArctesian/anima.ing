//! The hub asks the daemon on the device's next push; `--wait` reads the setup until the
//! daemon has answered (K8 Section 11).

use std::time::Duration;

use tokio::time::Instant;

use super::Setup;
use super::documents::{ScreenSharingSetUp, screen_sharing_set_up};
use super::status::setup_of;
use crate::devices::get::resolve;
use crate::failure::{Failure, exit};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::text::shell_word;

/// How often `--wait` reads the setup.
const POLL: Duration = Duration::from_secs(1);

#[derive(Debug, clap::Args)]
pub struct SetUpArgs {
    /// The device's ID or its exact name. A Linux device with an enrolled daemon.
    device: String,
    /// Wait until the daemon has answered and the setup is no longer PENDING.
    #[arg(long)]
    wait: bool,
    /// How many seconds --wait waits for the daemon.
    #[arg(
        long,
        default_value_t = 120,
        value_parser = clap::value_parser!(u64).range(1..=3600),
        requires = "wait"
    )]
    timeout: u64,
}

impl SetUpArgs {
    /// Prints the state of the setup and its message; never a password.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal (`VALIDATION` for a device
    /// that is not Linux or has no daemon); [`Failure::Ended`] when the setup ended with
    /// `NO_SERVER` or `FAILED` (exit 1), or when `--wait` ran out of time (exit 7).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device_id = resolve(&hub, &self.device).await?;
        let variables = screen_sharing_set_up::Variables {
            device_id: device_id.clone(),
        };
        let mut setup = Setup::from(
            hub.run::<ScreenSharingSetUp>(variables)
                .await?
                .set_up_screen_sharing,
        );
        if self.wait && setup.pending() {
            invocation
                .output
                .note("Waiting for the daemon of the device to answer.");
            setup = answered(&hub, &device_id, Duration::from_secs(self.timeout)).await?;
        }
        invocation.output.data(&setup, Setup::table)?;
        if setup.pending() {
            invocation.output.note(&format!(
                "The daemon answers on its next connection to the hub. To see the answer: \
                 anima device screen-sharing status {}",
                shell_word(&self.device)
            ));
        }
        setup.outcome()
    }
}

/// Reads the setup until it is no longer `PENDING`.
async fn answered(hub: &Hub, device_id: &str, limit: Duration) -> Result<Setup, Failure> {
    let deadline = Instant::now() + limit;
    loop {
        tokio::time::sleep(POLL).await;
        if let Some(setup) = setup_of(hub, device_id).await?
            && !setup.pending()
        {
            return Ok(setup);
        }
        if Instant::now() >= deadline {
            return Err(Failure::Ended {
                message: format!(
                    "The daemon did not answer in {} seconds. The setup stays PENDING and runs \
                     when the daemon next connects to the hub.",
                    limit.as_secs()
                ),
                status: exit::UNAVAILABLE,
            });
        }
    }
}
