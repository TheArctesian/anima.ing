//! `anima device screen-sharing`: the daemon of a Linux device sets up its VNC server with a
//! password that nobody types (LVS-001, LVS-010). The hub keeps the password; no command
//! selects or prints it.

pub mod documents;
pub mod set_up;
pub mod status;

use serde::Serialize;

use self::documents::{screen_sharing_set_up, screen_sharing_status};
use crate::failure::{Failure, exit};
use crate::hub::scalars::DateTime;
use crate::output::text::enum_name;
use crate::output::{Cell, Table, Tone};

#[derive(Debug, clap::Subcommand)]
pub enum ScreenSharingCommand {
    /// Ask the device's daemon to set up its VNC server with a new password.
    SetUp(set_up::SetUpArgs),
    /// Show the last setup of a device and its VNC settings.
    Status(status::StatusArgs),
}

impl ScreenSharingCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal, an unknown device or a setup that did not set the password.
    pub async fn run(self, invocation: &crate::invocation::Invocation) -> Result<(), Failure> {
        match self {
            Self::SetUp(args) => args.run(invocation).await,
            Self::Status(args) => args.run(invocation).await,
        }
    }
}

/// One setup as K1 `ScreenSharingSetup`, from either document.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    state: String,
    requested_at: DateTime,
    finished_at: Option<DateTime>,
    message: Option<String>,
}

impl Setup {
    /// True while the daemon has not answered.
    #[must_use]
    pub fn pending(&self) -> bool {
        self.state == "PENDING"
    }

    /// Adds the rows of the setup to a record table.
    pub fn rows(&self, table: &mut Table) {
        let tone = match self.state.as_str() {
            "SET" => Tone::Good,
            "PENDING" => Tone::Muted,
            _ => Tone::Bad,
        };
        table.pair("Setup", Cell::toned(&self.state, tone));
        table.pair("Requested at", self.requested_at.as_str());
        table.pair("Finished at", self.finished_at.as_deref().unwrap_or("-"));
        if let Some(message) = &self.message {
            table.pair("Message", message.as_str());
        }
    }

    fn table(&self) -> Table {
        let mut table = Table::record();
        self.rows(&mut table);
        table
    }

    /// How a command ends for this setup: `Ok` unless the daemon could not set the password.
    ///
    /// # Errors
    /// [`Failure::Ended`] (exit 1) for `NO_SERVER` and `FAILED`.
    pub fn outcome(&self) -> Result<(), Failure> {
        match self.state.as_str() {
            "NO_SERVER" | "FAILED" => Err(Failure::Ended {
                message: format!(
                    "Screen sharing is not set up: the setup ended with {}.",
                    self.state
                ),
                status: exit::FAILURE,
            }),
            _ => Ok(()),
        }
    }
}

impl From<screen_sharing_set_up::ScreenSharingSetUpSetUpScreenSharing> for Setup {
    fn from(setup: screen_sharing_set_up::ScreenSharingSetUpSetUpScreenSharing) -> Self {
        Self {
            state: enum_name(&setup.state),
            requested_at: setup.requested_at,
            finished_at: setup.finished_at,
            message: setup.message,
        }
    }
}

impl From<&screen_sharing_status::ScreenSharingStatusDeviceScreenSharingSetup> for Setup {
    fn from(setup: &screen_sharing_status::ScreenSharingStatusDeviceScreenSharingSetup) -> Self {
        Self {
            state: enum_name(&setup.state),
            requested_at: setup.requested_at.clone(),
            finished_at: setup.finished_at.clone(),
            message: setup.message.clone(),
        }
    }
}
