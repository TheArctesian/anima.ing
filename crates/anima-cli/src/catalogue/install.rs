//! `anima catalogue install`: asks the hub to install one entry on a device (R-234). When no
//! refusal applies, the hub queues it as a managed apply (task H60), and a person who signed in
//! gets the generated values that the entry names one time (task H288).

use super::documents::{CatalogueInstallAsk, catalogue_install_ask};
use crate::devices::get::resolve;
use crate::failure::{Failure, exit};
use crate::hosting;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::{clean, enum_name};

pub type Answer = catalogue_install_ask::CatalogueInstallAskInstallCatalogueEntry;
type Shown = catalogue_install_ask::CatalogueInstallAskInstallCatalogueEntryShownOnce;

#[derive(Debug, clap::Args)]
pub struct InstallArgs {
    /// The identifier of the entry, as `anima catalogue list` shows it.
    id: String,
    /// The device's ID or its exact name.
    #[arg(long)]
    device: String,
    /// The digest of the image (`sha256:...`, as `anima catalogue show` gives it): a
    /// generated entry is installed only when the request names it (OD-HOST-50).
    #[arg(long)]
    digest: Option<String>,
    /// Prepare the default install for separate operator review. Queues no install.
    #[arg(long, conflicts_with = "digest")]
    request: bool,
    /// Exact recipe revision from `anima catalogue plan`. Omit to read the current revision.
    #[arg(long, requires = "request")]
    recipe_revision: Option<String>,
}

/// The answer of the hub to the install of `entry` on `device` (an ID or an exact name),
/// with the digest that the request names.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown device; the hub's refusal.
pub async fn ask(
    hub: &Hub,
    entry: &str,
    device: &str,
    digest: Option<String>,
) -> Result<Answer, Failure> {
    let variables = catalogue_install_ask::Variables {
        entry_id: entry.to_owned(),
        device_id: resolve(hub, device).await?,
        digest,
    };
    Ok(hub
        .run::<CatalogueInstallAsk>(variables)
        .await?
        .install_catalogue_entry)
}

impl InstallArgs {
    /// Prints the direct-install answer or the scoped operator-review request receipt.
    ///
    /// # Errors
    /// [`Failure::Ended`] with exit status 1 when the hub refuses the install; the errors of
    /// [`ask`].
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        if self.request {
            let request =
                hosting::prepare(&hub, &self.device, self.id, self.recipe_revision).await?;
            return invocation.output.data(&request, hosting::prepared_table);
        }
        let answer = ask(&hub, &self.id, &self.device, self.digest).await?;
        if invocation.output.json() {
            invocation.output.data(&answer, |_| Table::record())?;
        }
        if answer.needs_open_to_network {
            invocation
                .output
                .note("The entry needs the setting Open to the network at the machine.");
        }
        if let Some(refusal) = answer.refusal {
            return Err(Failure::Ended {
                message: answer.reason.unwrap_or_else(|| enum_name(&refusal)),
                status: exit::FAILURE,
            });
        }
        match &answer.apply {
            Some(apply) => invocation.output.line(&format!(
                "Queued the install as apply {} of application {} ({}). Follow it with \
                 `anima containers apply-status {}`.",
                apply.id, apply.application_id, apply.state, apply.id
            ))?,
            None => invocation.output.line("The hub accepted the install.")?,
        }
        print_shown(invocation, &answer.shown_once)
    }
}

/// Prints each value that the hub shows one time with its label, on standard output, and the
/// note on standard error (CMD-014). With `--json` the values are in the answer. Nothing writes
/// them to a log (LOG-007).
fn print_shown(invocation: &Invocation, shown: &[Shown]) -> Result<(), Failure> {
    if shown.is_empty() || invocation.output.json() {
        return Ok(());
    }
    invocation
        .output
        .note("Shown one time: Anima does not show these values again.");
    for value in shown {
        let line = format!("{}: {}", clean(&value.label), clean(&value.value));
        invocation.output.line(&line)?;
    }
    Ok(())
}
