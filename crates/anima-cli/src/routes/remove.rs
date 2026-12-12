pub(crate) mod request;

use graphql_client::GraphQLQuery;

use super::documents::{RouteRemove, route_remove};
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::{Table, text::enum_name};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/routes/remove/target.graphql"
)]
struct RouteRemovalTarget;

#[derive(Debug, clap::Args)]
#[command(group = clap::ArgGroup::new("remove_mode").required(true).multiple(false).args(["id", "request", "status"]))]
pub struct RemoveArgs {
    /// A route ID to remove as the signed-in operator.
    id: Option<String>,
    /// Prepare removal of this route for independent browser review.
    #[arg(long, requires_all = ["name", "application", "device"])]
    request: Option<String>,
    /// The DNS name of the requested route.
    #[arg(long, requires = "request")]
    name: Option<String>,
    /// The stored application ID of the requested route.
    #[arg(long, requires = "request")]
    application: Option<String>,
    /// The stored device ID of the requested route.
    #[arg(long, requires = "request")]
    device: Option<String>,
    /// Read a removal request made by the current credential.
    #[arg(long)]
    status: Option<String>,
    /// Watch the scoped receipt for up to 30 seconds.
    #[arg(long, requires = "status")]
    watch: bool,
}

impl RemoveArgs {
    /// Selects direct removal, scoped preparation, or a scoped status read.
    ///
    /// # Errors
    /// An unknown route, a declined confirmation, a Hub refusal or an unverified removal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        if let Some(id) = self.status {
            if self.watch {
                let receipt = request::watch(&hub, &id).await?;
                return invocation
                    .output
                    .data(&receipt, |watch| request::status_table(&watch.request));
            }
            let receipt = request::status(&hub, &id).await?;
            return invocation.output.data(&receipt, request::status_table);
        }
        if let Some(route) = self.request {
            let input = request::Proposal {
                route_id: route,
                expected_name: self
                    .name
                    .ok_or_else(|| Failure::missing("The route's name", "--name"))?,
                application_id: self
                    .application
                    .ok_or_else(|| Failure::missing("The application ID", "--application"))?,
                device_id: self
                    .device
                    .ok_or_else(|| Failure::missing("The device ID", "--device"))?,
            };
            let pending = request::prepare(&hub, input).await?;
            return invocation.output.data(&pending, |row| {
                request::table(
                    (
                        &row.id,
                        &enum_name(&row.state),
                        &row.expires_at,
                        &row.review_path,
                    ),
                    row.blocker.as_ref().map(enum_name).as_deref(),
                    None,
                )
            });
        }
        let id = self
            .id
            .ok_or_else(|| Failure::missing("The route ID", "<route-id>"))?;
        remove_direct(invocation, &hub, &id).await
    }
}

async fn remove_direct(invocation: &Invocation, hub: &Hub, id: &str) -> Result<(), Failure> {
    let route = target(hub, id).await?.ok_or_else(|| Failure::NotFound {
        message: format!("No route has the ID {id}."),
        hint: Some(Hint::run("anima route list")),
    })?;
    if route.id != id {
        return Err(different_route());
    }
    invocation.prompter.confirm(&format!(
            "Remove route {} ({}) to application {} on device {}? The application, its data, DNS and tunnel configuration stay in place.",
            route.name, route.id, route.application_id, route.device_id,
        ))?;
    let removed = hub
        .run::<RouteRemove>(route_remove::Variables { id: id.to_owned() })
        .await?
        .remove_application_route;
    if removed != id {
        return Err(different_route());
    }
    confirm_absent(hub, &removed).await?;
    invocation.output.data(&removed, |id| {
        let mut table = Table::record();
        table.pair("Removed", id.as_str());
        table
    })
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
