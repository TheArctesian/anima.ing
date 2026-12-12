use graphql_client::GraphQLQuery;
use serde::Serialize;
use serde_json::{json, to_value};

use super::field;
use crate::{failure::Failure, hub::Hub, invocation::Invocation, output::Table};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/wildcard.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct DomainWildcardPreview;

#[derive(Debug, clap::Args)]
pub struct PlanArgs {
    /// The confirmed domain connection's ID.
    connection: String,
    /// The current positive revision from `anima domain inspect`.
    #[arg(long)]
    expected_ingress_revision: i64,
}

impl PlanArgs {
    pub(super) async fn run(self, invocation: &Invocation, hub: &Hub) -> Result<(), Failure> {
        let preview = plan(hub, self.connection, self.expected_ingress_revision).await?;
        invocation
            .output
            .data(&json!({ "preview": preview }), |_| table(&preview))
    }
}

pub(crate) async fn plan(
    hub: &Hub,
    connection: String,
    revision: i64,
) -> Result<
    Option<domain_wildcard_preview::DomainWildcardPreviewHostingDomainWildcardPreview>,
    Failure,
> {
    Ok(hub
        .run::<DomainWildcardPreview>(domain_wildcard_preview::Variables {
            connection,
            revision,
        })
        .await?
        .hosting_domain_wildcard_preview)
}

fn table(preview: &impl Serialize) -> Table {
    let row = to_value(preview).unwrap_or_default();
    let mut table = Table::record();
    if row.is_null() {
        table.pair("Status", "No such selected domain connection.");
        return table;
    }
    table.pair("Zone", field(&row, "zone"));
    table.pair("Ingress revision", field(&row, "ingressRevision"));
    table.pair("Preview", "Manual DNS guidance only");
    if let Some(record) = row.get("desired").filter(|entry| !entry.is_null()) {
        table.pair("Owner", field(record, "owner"));
        table.pair(
            "Desired record",
            format!("{} {}", field(record, "kind"), field(record, "value")),
        );
        table.pair("TTL", "Unspecified");
    } else {
        table.pair("Desired record", "Target unconfigured");
    }
    table.pair("Digest", field(&row, "digest"));
    let evidence = &row["evidence"];
    for (label, name) in [
        ("Ownership", "ownership"),
        ("Observed wildcard", "wildcard"),
        ("Apex", "apex"),
        ("Explicit records", "explicitRecords"),
        ("Delegation", "delegation"),
        ("Origin reachability", "originReachability"),
        ("Certificate coverage", "certificateCoverage"),
        ("Serving", "serving"),
    ] {
        table.pair(label, field(evidence, name));
    }
    table
}
