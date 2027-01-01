//! The domains of the person: manual connections (H115), where the browser operator selects the
//! zone, and connected accounts at DNS providers ([`dns`]).

pub(crate) mod dns;
mod documents;
pub(crate) mod ingress;
pub(crate) mod wildcard;

use serde::Serialize;
use serde_json::{Value, json, to_value};

use self::documents::{
    DomainConnect, DomainStatus, DomainZones, domain_connect, domain_status, domain_zones,
};
use crate::{failure::Failure, hub::Hub, invocation::Invocation, output::Table};

#[derive(Debug, clap::Subcommand)]
pub enum DomainCommand {
    /// List every domain in the connected DNS accounts.
    List(dns::reading::ListArgs),
    /// List the DNS records of a domain as the provider has them now.
    Records(dns::reading::RecordsArgs),
    /// Connected accounts at DNS providers (list, connect, disconnect).
    Account {
        #[command(subcommand)]
        command: dns::account::AccountCommand,
    },
    /// Exact changes of DNS records (create, replace, remove, show, approve).
    Change {
        #[command(subcommand)]
        command: dns::change::ChangeCommand,
    },
    /// Prepare a manual domain connection and return its browser review path.
    Connect(ConnectArgs),
    /// List the confirmed zones visible to this credential.
    Zones,
    /// Read the current status of a domain connection request.
    Status {
        /// The opaque request ID returned by domain connect.
        id: String,
    },
    /// Prepare scoped ingress guidance for a confirmed domain.
    Ingress(ingress::PrepareArgs),
    /// Read ingress guidance and a scoped proposal.
    Inspect(ingress::InspectArgs),
    /// Preview the desired manual wildcard record for an approved ingress revision.
    Plan(wildcard::PlanArgs),
}

#[derive(
    Clone, Copy, Debug, Default, clap::ValueEnum, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Provider {
    #[default]
    Manual,
    Cloudflare,
}

#[derive(Debug, clap::Args)]
pub struct ConnectArgs {
    /// The connection mode. For Cloudflare, use `anima domain account connect`.
    #[arg(long, default_value = "manual")]
    provider: Provider,
    /// An exact proposed DNS zone. The browser operator can choose it if omitted.
    #[arg(long)]
    zone: Option<String>,
}

impl DomainCommand {
    /// Runs a scoped Hub request.
    ///
    /// # Errors
    /// A Hub refusal, missing credential, invalid response or output failure.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Records(args) => args.run(invocation).await,
            Self::Account { command } => command.run(invocation).await,
            Self::Change { command } => command.run(invocation).await,
            Self::Connect(args) => {
                let request = connect(&hub, args.provider, args.zone).await?;
                invocation
                    .output
                    .data(&json!({ "connection": request }), |_| record(&request))
            }
            Self::Zones => {
                let zones = zones(&hub).await?;
                invocation
                    .output
                    .data(&json!({ "zones": zones }), |_| table(&zones))
            }
            Self::Status { id } => {
                let request = status(&hub, id).await?;
                invocation
                    .output
                    .data(&json!({ "connection": request }), |_| {
                        request.as_ref().map_or_else(
                            || {
                                let mut view = Table::record();
                                view.pair("Status", "No such domain connection request.");
                                view
                            },
                            record,
                        )
                    })
            }
            Self::Ingress(args) => args.run(invocation, &hub).await,
            Self::Inspect(args) => args.run(invocation, &hub).await,
            Self::Plan(args) => args.run(invocation, &hub).await,
        }
    }
}

pub(crate) async fn connect(
    hub: &Hub,
    provider: Provider,
    zone: Option<String>,
) -> Result<domain_connect::DomainConnection, Failure> {
    let provider = match provider {
        Provider::Manual => domain_connect::HostingDomainProvider::MANUAL,
        Provider::Cloudflare => domain_connect::HostingDomainProvider::CLOUDFLARE,
    };
    let variables = domain_connect::Variables {
        input: domain_connect::HostingDomainInput { provider, zone },
    };
    Ok(hub
        .run::<DomainConnect>(variables)
        .await?
        .prepare_hosting_domain_connection)
}

pub(crate) async fn zones(hub: &Hub) -> Result<Vec<domain_zones::DomainConnection>, Failure> {
    Ok(hub
        .run::<DomainZones>(domain_zones::Variables)
        .await?
        .hosting_domain_zones)
}

pub(crate) async fn status(
    hub: &Hub,
    id: String,
) -> Result<Option<domain_status::DomainConnection>, Failure> {
    Ok(hub
        .run::<DomainStatus>(domain_status::Variables { id })
        .await?
        .hosting_domain_status)
}

fn field(row: &Value, name: &str) -> String {
    match row.get(name).filter(|value| !value.is_null()) {
        None => "—".into(),
        Some(Value::String(text)) => text.clone(),
        Some(value) => value.to_string(),
    }
}

fn record(row: &impl Serialize) -> Table {
    let row = to_value(row).unwrap_or_default();
    let mut view = Table::record();
    for (label, name) in [
        ("ID", "id"),
        ("Provider", "provider"),
        ("Proposed zone", "proposedZone"),
        ("Selected zone", "zone"),
        ("State", "state"),
        ("Review path", "reviewPath"),
        ("Request expires", "expiresAt"),
        ("Account", "account"),
        ("Observed capabilities", "capabilities"),
        ("Selected at", "selectedAt"),
        ("Last verification", "lastVerifiedAt"),
        ("Credential expires", "credentialExpiresAt"),
        ("Reconnect reason", "reconnectReason"),
    ] {
        view.pair(label, field(&row, name));
    }
    view
}

fn table(rows: &[impl Serialize]) -> Table {
    let mut table = Table::new(vec!["ZONE", "ID", "STATE", "LAST VERIFICATION"]);
    for row in rows {
        let row = to_value(row).unwrap_or_default();
        table.row(
            ["zone", "id", "state", "lastVerifiedAt"]
                .map(|name| field(&row, name).into())
                .to_vec(),
        );
    }
    table
}
