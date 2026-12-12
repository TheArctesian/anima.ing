//! Read only the exact installed repository settlement.

use graphql_client::GraphQLQuery;
use uuid::Uuid;

use crate::{
    failure::Failure,
    hub::{Hub, scalars::DateTime},
    invocation::Invocation,
    output::Table,
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/containers/apply/source/applied.graphql",
    response_derives = "Debug, Serialize"
)]
struct ApplicationAppliedSourceRead;

pub(crate) async fn read(
    hub: &Hub,
    (application, device): (String, String),
) -> Result<
    Option<application_applied_source_read::ApplicationAppliedSourceReadApplicationAppliedSource>,
    Failure,
> {
    let application_id = exact(application, "application")?;
    let device_id = exact(device, "machine")?;
    Ok(hub
        .run::<ApplicationAppliedSourceRead>(application_applied_source_read::Variables {
            application_id,
            device_id,
        })
        .await?
        .application_applied_source)
}

pub(super) async fn show(invocation: &Invocation, target: (String, String)) -> Result<(), Failure> {
    let applied = read(&invocation.hub()?, target).await?;
    invocation.output.data(&applied, |proof| {
        let mut table = Table::record();
        if let Some(proof) = proof {
            table.pair("Applied repository commit", proof.commit.as_str());
            table.pair("Settled at", proof.settled_at.as_str());
        } else {
            table.pair("Applied repository commit", "Unavailable");
        }
        table
    })
}

fn exact(value: String, name: &str) -> Result<String, Failure> {
    if value
        .parse::<Uuid>()
        .is_ok_and(|id| !id.is_nil() && id.to_string() == value)
    {
        Ok(value)
    } else {
        Err(Failure::Usage {
            message: format!("Enter the exact {name} UUID."),
            hint: None,
        })
    }
}
