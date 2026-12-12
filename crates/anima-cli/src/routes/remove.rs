use graphql_client::GraphQLQuery;

use super::documents::{RouteRemove, route_remove};
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/routes/remove/target.graphql"
)]
struct RouteRemovalTarget;

#[derive(Debug, clap::Args)]
pub struct RemoveArgs {
    /// The route's ID (`anima route list`).
    id: String,
}

impl RemoveArgs {
    /// Reviews one route, confirms its removal and re-reads the exact route ID.
    ///
    /// # Errors
    /// An unknown route, a declined confirmation, a Hub refusal or an unverified removal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let route = target(&hub, &self.id)
            .await?
            .ok_or_else(|| Failure::NotFound {
                message: format!("No route has the ID {}.", self.id),
                hint: Some(Hint::run("anima route list")),
            })?;
        if route.id != self.id {
            return Err(different_route());
        }
        invocation.prompter.confirm(&format!(
            "Remove route {} ({}) to application {} on device {}? The application, its data, DNS and tunnel configuration stay in place.",
            route.name, route.id, route.application_id, route.device_id,
        ))?;
        let removed = hub
            .run::<RouteRemove>(route_remove::Variables {
                id: self.id.clone(),
            })
            .await?
            .remove_application_route;
        if removed != self.id {
            return Err(different_route());
        }
        confirm_absent(&hub, &removed).await?;
        invocation.output.data(&removed, |id| {
            let mut table = Table::record();
            table.pair("Removed", id.as_str());
            table
        })
    }
}

async fn target(
    hub: &Hub,
    id: &str,
) -> Result<Option<route_removal_target::RouteRemovalTargetApplicationRoute>, Failure> {
    Ok(hub
        .run::<RouteRemovalTarget>(route_removal_target::Variables { id: id.to_owned() })
        .await?
        .application_route)
}

async fn confirm_absent(hub: &Hub, id: &str) -> Result<(), Failure> {
    match target(hub, id).await {
        Ok(None) => Ok(()),
        Ok(Some(_)) => Err(Failure::Conflict {
            message: "The Hub acknowledged removal but still returned a route on re-read. Use anima route show to check it again.".to_owned(),
        }),
        Err(error) => Err(Failure::NotDelivered {
            message: format!("The Hub acknowledged removal but the verification read failed: {error} Use anima route show to check it again."),
        }),
    }
}

fn different_route() -> Failure {
    Failure::Conflict {
        message:
            "The Hub returned a different route ID. Use anima route list to verify the target."
                .to_owned(),
    }
}
