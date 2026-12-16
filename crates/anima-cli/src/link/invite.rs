//! The invite shows once, on standard output or in a `0600` file only, and never goes on a command
//! line, into a log or into a note (LNK-003, CMD-014, LOG-007).

use serde_json::json;
use zeroize::Zeroizing;

use super::documents::{LinkInvite, link_invite};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::one_time_secret::{Secret, ToFile, Works, show_once};

#[derive(Debug, clap::Args)]
pub struct InviteArgs {
    /// Optional override for the device's own name (up to 64 visible characters).
    #[arg(default_value = "")]
    name: String,
    #[command(flatten)]
    to_file: ToFile,
}

impl InviteArgs {
    /// Makes the invite and shows it once; its expiry goes to standard error (or the `--json`
    /// answer).
    ///
    /// # Errors
    /// [`Failure`] for a hub refusal (`VALIDATION` for the name, `FORBIDDEN` for an API key,
    /// `UNAVAILABLE` when the hub has no link) or a file that cannot be written.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        self.to_file.check()?;
        let hub = invocation.hub()?;
        let answer = hub
            .run::<LinkInvite>(link_invite::Variables {
                name: self.name.clone(),
            })
            .await?
            .create_link_invite;
        let invite = Zeroizing::new(answer.invite);
        let device = if self.name.is_empty() {
            "the joining device"
        } else {
            &self.name
        };
        invocation.output.note(&format!(
            "Invite for {}; it expires {}. On the device: anima-link join, then paste it.",
            device, answer.expires_at
        ));
        let public = json!({ "name": self.name, "expiresAt": answer.expires_at });
        let secret = Secret {
            label: "invite",
            field: "invite",
            value: &invite,
            to_file: &self.to_file,
            works: Works::Once,
        };
        show_once(invocation, &secret, public)
    }
}

#[derive(Debug, clap::Args)]
pub struct ExitArgs {
    target: String,
    caller: String,
    #[command(flatten)]
    to_file: ToFile,
}

impl ExitArgs {
    /// # Errors
    /// Fails when the operator or either device is unavailable.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        use super::documents::{LinkExit, link_exit};
        self.to_file.check()?;
        let answer = invocation
            .hub()?
            .run::<LinkExit>(link_exit::Variables {
                target: self.target,
                caller: self.caller,
            })
            .await?;
        let value = Zeroizing::new(answer.open_internet_exit);
        show_once(
            invocation,
            &Secret {
                label: "exit",
                field: "exit",
                value: &value,
                to_file: &self.to_file,
                works: Works::Once,
            },
            json!({}),
        )
    }
}
