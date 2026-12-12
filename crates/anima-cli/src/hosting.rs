//! Hosting request preparation and status use the same Hub documents as MCP (H65).

mod documents;
pub(crate) mod machine;
pub(crate) mod readiness;

use std::time::Duration;

use serde::Serialize;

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
    /// Repeat the authorized status read until the request changes state or reaches the limit.
    Watch {
        /// The request ID returned by Hosting request.
        id: String,
        /// Maximum number of checks, one per second.
        #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u16).range(1..=120))]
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
                output.data(&result, |watch| status_table(&watch.request))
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
    hub.run::<HostingStatus>(hosting_status::Variables { id: id.to_owned() })
        .await?
        .hosting_request
        .ok_or_else(|| Failure::NotFound {
            message: "That Hosting request is unavailable.".to_owned(),
            hint: None,
        })
}

#[derive(Serialize)]
pub(crate) struct WatchResult {
    request: Status,
    terminal: bool,
    checks: u16,
}

pub(crate) async fn watch(hub: &Hub, id: &str, limit: u16) -> Result<WatchResult, Failure> {
    let limit = limit.clamp(1, 120);
    let mut checks = 1;
    let mut request = status(hub, id).await?;
    while !terminal(&request) && checks < limit {
        tokio::time::sleep(Duration::from_secs(1)).await;
        request = status(hub, id).await?;
        checks += 1;
    }
    let terminal = terminal(&request);
    Ok(WatchResult {
        request,
        terminal,
        checks,
    })
}

fn terminal(request: &Status) -> bool {
    use hosting_status::{HostingRequestState, WorkJobState};
    match request.state {
        HostingRequestState::PENDING_REVIEW => false,
        HostingRequestState::QUEUED => matches!(
            request.job_state,
            Some(WorkJobState::DONE | WorkJobState::FAILED | WorkJobState::STOPPED)
        ),
        _ => true,
    }
}

fn capability_table(rows: &Vec<Capability>) -> Table {
    let mut table = Table::new(vec!["ACTION", "PREPARE", "EXECUTE", "BLOCKER"]);
    for row in rows {
        table.row(vec![
            enum_name(&row.action).into(),
            row.can_prepare.to_string().into(),
            row.can_execute.to_string().into(),
            enum_name(&row.blocker).into(),
        ]);
    }
    table
}

fn prepared_table(item: &Prepared) -> Table {
    let mut table = request_table(
        &item.id,
        &enum_name(&item.state),
        &item.expires_at,
        &item.review_path,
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
        &item.expires_at,
        &item.review_path,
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

fn request_table(id: &str, state: &str, expires: &str, review: &str) -> Table {
    let mut table = Table::new(vec!["FIELD", "VALUE"]);
    table.pair("Request", id);
    table.pair("Handoff", state);
    table.pair("Expires", expires);
    table.pair("Browser path", review);
    table
}
