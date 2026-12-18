//! Hosting request preparation and status use the same Hub documents as MCP (H65).

mod documents;
pub(crate) mod machine;
mod polling;
use polling::CatalogueWatchResult;
pub(crate) use polling::{DEFAULT_WATCH_CHECKS, WatchResult, watch, watch_receipts};
pub(crate) mod readiness;

use documents::{
    HostingCapabilities, HostingCatalogueRevision, HostingPrepare, HostingStatus,
    hosting_capabilities, hosting_catalogue_revision, hosting_prepare, hosting_status,
};

use crate::{
    devices::get::resolve,
    failure::Failure,
    hub::Hub,
    invocation::Invocation,
    output::{Table, text::enum_name},
};

pub(crate) type Capability = hosting_capabilities::HostingCapabilitiesHostingCapabilities;
pub(crate) type Prepared = hosting_prepare::HostingPreparePrepareHostingRequest;
pub(crate) type Status = hosting_status::HostingStatusHostingRequest;

#[derive(Debug, clap::Subcommand)]
pub enum HostingCommand {
    /// Show which Hosting requests this credential can prepare.
    Capabilities,
    /// Read one machine’s SSH, Docker, daemon and Compose readiness observations.
    Readiness(readiness::Args),
    /// Show the next setup steps for the operator or owner of one machine.
    Setup(readiness::setup::SetupArgs),
    /// Read the applications, model copies, volumes and routes of one machine.
    Machine(machine::Args),
    /// Prepare a catalogue install for a separate operator review.
    Request {
        /// Target device ID or exact name.
        device: String,
        /// Catalogue entry ID.
        entry: String,
        /// Reviewed recipe revision. With no revision, read the current one before preparing.
        #[arg(long)]
        recipe_revision: Option<String>,
    },
    /// Read a request made by this credential.
    Status {
        /// The request ID returned by Hosting request.
        id: String,
    },
    /// Follow the authorized request and its install until completion or the check limit.
    Watch {
        /// The request ID returned by Hosting request.
        id: String,
        /// Maximum number of checks, one per second.
        #[arg(long, default_value_t = DEFAULT_WATCH_CHECKS, value_parser = clap::value_parser!(u16).range(1..=120))]
        checks: u16,
    },
}

impl HostingCommand {
    /// Run a Hosting request command against the current Hub.
    ///
    /// # Errors
    /// A missing request or recipe, or a Hub refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let output = &invocation.output;
        match self {
            Self::Readiness(args) => args.run(&hub, output).await,
            Self::Setup(args) => args.run(&hub, output).await,
            Self::Machine(args) => args.run(&hub, output).await,
            Self::Capabilities => output.data(&capabilities(&hub).await?, capability_table),
            Self::Request {
                device,
                entry,
                recipe_revision,
            } => {
                let item = prepare(&hub, &device, entry, recipe_revision).await?;
                output.data(&item, prepared_table)
            }
            Self::Status { id } => output.data(&status(&hub, &id).await?, status_table),
            Self::Watch { id, checks } => {
                let result = watch(&hub, &id, checks).await?;
                output.data(&result, watch_table)
            }
        }
    }
}

pub(crate) async fn capabilities(hub: &Hub) -> Result<Vec<Capability>, Failure> {
    Ok(hub
        .run::<HostingCapabilities>(hosting_capabilities::Variables {})
        .await?
        .hosting_capabilities)
}

pub(crate) async fn prepare(
    hub: &Hub,
    device: &str,
    entry: String,
    recipe_revision: Option<String>,
) -> Result<Prepared, Failure> {
    let device_id = resolve(hub, device).await?;
    let recipe_revision = match recipe_revision {
        Some(revision) => revision,
        None => catalogue_revision(hub, &entry).await?,
    };
    let input = hosting_prepare::HostingRequestInput::CatalogueInstall(
        hosting_prepare::HostingCatalogueIntentInput {
            device_id,
            entry_id: entry,
            recipe_revision,
        },
    );
    Ok(hub
        .run::<HostingPrepare>(hosting_prepare::Variables { input })
        .await?
        .prepare_hosting_request)
}

async fn catalogue_revision(hub: &Hub, id: &str) -> Result<String, Failure> {
    let result = hub
        .run::<HostingCatalogueRevision>(hosting_catalogue_revision::Variables {
            id: id.to_owned(),
        })
        .await?;
    result
        .catalogue_entry
        .map(|entry| entry.hosting_revision)
        .ok_or_else(|| Failure::NotFound {
            message: "That catalogue entry is unavailable.".to_owned(),
            hint: None,
        })
}

pub(crate) async fn status(hub: &Hub, id: &str) -> Result<Status, Failure> {
    let id = uuid::Uuid::parse_str(id).map_or_else(|_| id.to_owned(), |uuid| uuid.to_string());
    let row = hub
        .run::<HostingStatus>(hosting_status::Variables { id: id.clone() })
        .await?
        .hosting_request
        .ok_or_else(|| Failure::NotFound {
            message: "That Hosting request is unavailable.".to_owned(),
            hint: None,
        })?;
    polling::binding::checked(&id, row)
}

fn capability_table(rows: &Vec<Capability>) -> Table {
    let mut table = Table::new(vec!["ACTION", "PREPARE", "EXECUTE", "BLOCKER"]);
    for row in rows {
        table.row(vec![
            enum_name(&row.action).into(),
            row.can_prepare.to_string().into(),
            row.can_execute.to_string().into(),
            Some(&enum_name(&row.blocker)),
        ]);
    }
    table
}

pub(crate) fn prepared_table(item: &Prepared) -> Table {
    let mut table = request_table(
        &item.id,
        &enum_name(&item.state),
        (&item.expires_at, &item.review_path),
        item.blocker.as_ref().map(enum_name).as_deref(),
    );
    table.pair(
        "Machine",
        format!("{} ({})", item.device_name, item.device_id),
    );
    table.pair(
        "Recipe",
        format!("{} {}", item.entry_name, item.entry_version),
    );
    table
}

fn status_table(item: &Status) -> Table {
    let mut table = request_table(
        &item.id,
        &enum_name(&item.state),
        (&item.expires_at, &item.review_path),
        item.blocker.as_ref().map(enum_name).as_deref(),
    );
    if let Some(job) = &item.job_id {
        table.pair("Job", job.as_str());
        table.pair(
            "Job state",
            item.job_state
                .as_ref()
                .map_or_else(|| "Unavailable".to_owned(), enum_name),
        );
    }
    if let Some(application) = &item.application_id {
        table.pair("Application", application.as_str());
    }
    table
}

fn watch_table(watch: &CatalogueWatchResult) -> Table {
    let mut table = status_table(&watch.watch.request);
    if let Some(install) = &watch.install {
        table.pair("Apply state", install.state.unwrap_or("Unavailable"));
        table.pair(
            "Observed health",
            install.observed_health.unwrap_or("Unavailable"),
        );
        if install.state.is_none() {
            table.pair("Next step", "The apply result is unconfirmed. Check this request again before starting another install.");
        }
        if let Some(failure) = install.failure {
            table.pair("Failure", failure);
            table.pair(
                "Next step",
                "Review the failed operation before preparing a new install.",
            );
        }
    }
    if !watch.watch.terminal && !polling::hosted_hold(&watch.watch.request) {
        table.pair(
            "Follow",
            "Run this watch again with the same request ID to resume.",
        );
    }
    table
}

fn request_table(
    id: &str,
    state: &str,
    (expires, review): (&str, &str),
    blocker: Option<&str>,
) -> Table {
    let mut table = Table::new(vec!["FIELD", "VALUE"]);
    table.pair("Request", id);
    table.pair("Handoff", state);
    table.pair("Expires", expires);
    match blocker {
        Some("HOSTED_APPROVAL_UNAVAILABLE") => {
            table.pair(
                "Approval",
                "Unavailable on this hosted Hub. No install has started.",
            );
        }
        Some("OPERATOR_APPROVAL_REQUIRED") => {
            table.pair(
                "Approval",
                "A signed-in operator must review this request in a separate browser.",
            );
            table.pair("Browser path", review);
        }
        _ => table.pair("Browser path", review),
    }
    table
}
