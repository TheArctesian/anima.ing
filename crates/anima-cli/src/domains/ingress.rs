use graphql_client::GraphQLQuery;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json, to_value};

use super::field;
use crate::{
    failure::Failure,
    hub::{Hub, scalars::DateTime},
    invocation::Invocation,
    output::Table,
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/ingress.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct DomainIngressPrepare;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/ingress.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct DomainIngressInspect;

#[derive(Clone, Copy, Debug, clap::ValueEnum, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Mode {
    ManualDns,
    PublicOrigin,
    CloudflareTunnel,
}

#[derive(Debug, clap::Args)]
pub struct PrepareArgs {
    /// The confirmed domain connection's ID.
    connection: String,
    /// The mode to review in the Hub browser.
    #[arg(long)]
    mode: Mode,
    /// The current ingress revision when replacing an existing selection.
    #[arg(long)]
    expected_revision: Option<i64>,
}

#[derive(Debug, clap::Args)]
pub struct InspectArgs {
    /// The confirmed domain connection's ID.
    connection: String,
    /// Include the current state of this scoped proposal.
    #[arg(long)]
    request: Option<String>,
}

impl PrepareArgs {
    pub(super) async fn run(self, invocation: &Invocation, hub: &Hub) -> Result<(), Failure> {
        let proposal = prepare(hub, self.connection, self.mode, self.expected_revision).await?;
        invocation
            .output
            .data(&json!({ "proposal": proposal }), |_| {
                proposal_table(&proposal)
            })
    }
}

impl InspectArgs {
    pub(super) async fn run(self, invocation: &Invocation, hub: &Hub) -> Result<(), Failure> {
        let found = inspect(hub, self.connection, self.request).await?;
        invocation
            .output
            .data(&json!({ "ingress": found }), |_| inspect_table(&found))
    }
}

pub(crate) async fn prepare(
    hub: &Hub,
    connection: String,
    mode: Mode,
    expected_revision: Option<i64>,
) -> Result<domain_ingress_prepare::DomainIngressProposal, Failure> {
    use domain_ingress_prepare::{HostingDomainIngressInput, HostingDomainIngressMode, Variables};
    let mode = match mode {
        Mode::ManualDns => HostingDomainIngressMode::MANUAL_DNS,
        Mode::PublicOrigin => HostingDomainIngressMode::PUBLIC_ORIGIN,
        Mode::CloudflareTunnel => HostingDomainIngressMode::CLOUDFLARE_TUNNEL,
    };
    let input = HostingDomainIngressInput {
        connection_id: connection,
        mode,
        expected_revision,
    };
    Ok(hub
        .run::<DomainIngressPrepare>(Variables { input })
        .await?
        .prepare_hosting_domain_ingress)
}

pub(crate) async fn inspect(
    hub: &Hub,
    connection: String,
    request: Option<String>,
) -> Result<Option<domain_ingress_inspect::DomainIngressInspectHostingDomainIngress>, Failure> {
    let variables = domain_ingress_inspect::Variables {
        connection,
        request,
    };
    Ok(hub
        .run::<DomainIngressInspect>(variables)
        .await?
        .hosting_domain_ingress)
}

fn proposal_table(proposal: &impl Serialize) -> Table {
    let row = to_value(proposal).unwrap_or_default();
    let mut table = Table::record();
    for (label, name) in [
        ("Zone", "zone"),
        ("Proposal", "id"),
        ("Mode", "mode"),
        ("State", "state"),
        ("Proposed against revision", "expectedRevision"),
        ("Selected revision", "revision"),
        ("Review path", "reviewPath"),
        ("Expires", "expiresAt"),
        ("Digest", "digest"),
    ] {
        table.pair(label, field(&row, name));
    }
    target(&mut table, &row);
    table
}

fn inspect_table(found: &impl Serialize) -> Table {
    let row = to_value(found).unwrap_or_default();
    let mut table = Table::record();
    if row.is_null() {
        table.pair("Status", "No such selected domain connection.");
        return table;
    }
    for (label, name) in [
        ("Zone", "zone"),
        ("Connection", "connectionId"),
        ("DNS proof", "dnsProof"),
        ("Origin reachability", "originReachability"),
        ("Certificate", "certificate"),
        ("Serving", "serving"),
    ] {
        table.pair(label, field(&row, name));
    }
    if let Some(current) = row.get("current").filter(|entry| !entry.is_null()) {
        table.pair("Selected revision", field(current, "revision"));
        table.pair(
            "Matches Hub configuration",
            field(current, "configurationMatches"),
        );
        target(&mut table, current);
    }
    if let Some(proposal) = row.get("proposal").filter(|entry| !entry.is_null()) {
        table.pair("Proposal", field(proposal, "id"));
        table.pair("Proposal state", field(proposal, "state"));
        table.pair("Review path", field(proposal, "reviewPath"));
        target(&mut table, proposal);
    }
    table
}

fn target(table: &mut Table, row: &Value) {
    let previous = row["guidanceState"] == "PREVIOUS";
    let label = if previous {
        "Previous DNS guidance"
    } else {
        "DNS guidance"
    };
    if let Some(record) = row.get("record").filter(|entry| !entry.is_null()) {
        table.pair(
            label,
            format!("{} {}", field(record, "kind"), field(record, "value")),
        );
    } else {
        table.pair(label, "Target unconfigured");
    }
    if previous {
        table.pair("Before use", "Review new guidance in the Hub browser.");
    }
}
