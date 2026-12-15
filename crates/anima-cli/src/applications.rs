//! Read application inventory and operator-scoped work history (H78, H82, CMD-030).

pub(crate) mod configuration;
pub(crate) mod documents;
pub(crate) mod history;
pub(crate) mod reading;
pub(crate) mod removal;
pub(crate) mod repositories;
pub(crate) mod rows;

use serde::Serialize;

use crate::containers::apply::back;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::text::enum_name;
use crate::output::{Cell, Table};

use reading::{Filter, Inventory};
use rows::{Application, Kind};

struct Machine {
    id: String,
    name: Option<String>,
}

#[derive(Debug, clap::Subcommand)]
pub enum ApplicationCommand {
    /// List observed managed applications, unmanaged Compose projects, and standalone containers.
    List(ListArgs),
    /// Read one exact application selection on one device.
    Show(ShowArgs),
    /// List repository choices or observe the exact branch SHAs available for a Compose deployment.
    Repositories(repositories::Repositories),
    /// Roll back a verified installation to the images kept on its machine. Volumes keep their current data.
    Rollback(back::Back),
    /// Read one image rollback receipt and its observed health. Does not queue another.
    RollbackStatus(back::Status),
    /// Read the removal impact for a managed application. Changes nothing.
    RemovePlan(removal::Args),
    /// Read a managed application’s install, update and removal history with operator authority.
    History(history::Args),
    /// Read the recorded restart declarations of one managed installation.
    Config(configuration::Args),
    /// Compare a local restart declaration with one freshly read service. Changes nothing.
    Diff(configuration::diff::Args),
}

#[derive(Debug, clap::Args)]
pub struct ListArgs {
    /// One device ID or exact name. Otherwise read machines that have SSH turned on.
    #[arg(long)]
    device: Option<String>,
    /// A case-insensitive part of the application or a member container name.
    #[arg(long)]
    search: Option<String>,
    /// Select managed applications, unmanaged projects, or standalone containers.
    #[arg(long, value_enum)]
    kind: Option<Kind>,
    /// Number of applications to return, 1 to 100.
    #[arg(long, default_value_t = 25, value_parser = clap::value_parser!(u16).range(1..=100))]
    limit: u16,
    /// Continue from nextCursor with the same filters.
    #[arg(long)]
    after: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    /// The exact selection ID printed by application list.
    selection: String,
    /// The device ID or exact name on which the selection was seen.
    #[arg(long)]
    device: String,
}

#[derive(Serialize)]
pub(crate) struct Shown {
    pub(crate) application: Application,
}

impl ApplicationCommand {
    /// Read safe application inventory through the hub.
    ///
    /// # Errors
    /// Invalid filters or target, a missing application, or a hub refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Diff(args) => args.run(&invocation.hub()?, invocation.output).await,
            Self::Config(args) => args.run(&invocation.hub()?, invocation.output).await,
            Self::RemovePlan(args) => args.run(&invocation.hub()?, invocation.output).await,
            Self::List(args) => {
                let hub = invocation.hub()?;
                let filter = Filter {
                    device: args.device,
                    search: args.search,
                    kind: args.kind,
                };
                let inventory =
                    reading::list(&hub, filter, usize::from(args.limit), args.after.as_deref())
                        .await?;
                invocation.output.data(&inventory, table)?;
                if let Some(after) = &inventory.next_cursor {
                    invocation.output.note(&format!(
                        "Continue with the same filters and --after {after}."
                    ));
                }
                Ok(())
            }
            Self::History(args) => args.run(&invocation.hub()?, &invocation.output).await,
            Self::Show(args) => {
                let hub = invocation.hub()?;
                let application = reading::show(&hub, &args.device, &args.selection).await?;
                invocation
                    .output
                    .data(&Shown { application }, |found| detail(&found.application))
            }
            Self::Repositories(args) => args.run(invocation).await,
            Self::Rollback(args) => args.run(invocation).await,
            Self::RollbackStatus(args) => args.run(invocation).await,
        }
    }
}

fn table(inventory: &Inventory) -> Table {
    let mut table = Table::new(vec![
        "SELECTION",
        "DEVICE",
        "NAME",
        "KIND",
        "STATE",
        "RUNNING",
        "ADOPTION",
    ]);
    for row in &inventory.applications {
        table.row(vec![
            Cell::new(&row.selection_id),
            Cell::new(row.machine.as_deref().unwrap_or(&row.device_id)),
            Cell::new(&row.name),
            enum_name(&row.kind).into(),
            Cell::status(&row.state),
            format!("{}/{}", row.running_count, row.container_count).into(),
            adoption(row).into(),
        ]);
    }
    for error in &inventory.errors {
        table.row(vec![
            "-".into(),
            Cell::new(error.machine.as_deref().unwrap_or(&error.device_id)),
            "-".into(),
            "unread".into(),
            error.code.as_str().into(),
            Cell::new(&error.reason),
            "-".into(),
        ]);
    }
    table
}

fn adoption(item: &Application) -> &'static str {
    match (item.kind, item.adopted) {
        (Kind::Project, Some(true)) => "Adopted at machine",
        (Kind::Project, Some(false)) => "Not adopted",
        (Kind::Project, None) => "Unknown",
        _ => "-",
    }
}

fn detail(item: &Application) -> Table {
    let mut table = Table::record();
    table.pair("Name", Cell::new(&item.name));
    table.pair("Selection", Cell::new(&item.selection_id));
    table.pair("Device", item.device_id.as_str());
    table.pair("Kind", enum_name(&item.kind));
    table.pair("State", Cell::status(&item.state));
    if item.kind == Kind::Project {
        table.pair("Adoption", adoption(item));
    }
    table.pair(
        "Running",
        format!("{}/{}", item.running_count, item.container_count),
    );
    for member in &item.members {
        table.pair(
            "Container",
            Cell::new(&format!("{} ({})", member.name, member.id)),
        );
    }
    table
}
