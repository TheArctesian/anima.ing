use super::documents::{RouteCheck, route_check};
use super::shown;
use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Args)]
pub struct CheckArgs {
    /// The route's ID (`anima route list`).
    id: String,
    /// Include the observed DNS state and the Hub's first serving blocker in JSON and include transport guidance.
    #[arg(long)]
    diagnose: bool,
    /// Prepare a request for a separate operator review. Performs no DNS lookup.
    #[arg(long, conflicts_with = "diagnose")]
    prepare: bool,
}

impl CheckArgs {
    /// # Errors
    /// The hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if self.prepare {
            let request = super::check_request::prepare(&invocation.hub()?, self.id).await?;
            return invocation
                .output
                .data(&request, super::check_request::table);
        }
        let route = invocation
            .hub()?
            .run::<RouteCheck>(route_check::Variables { id: self.id })
            .await?
            .check_application_route;
        if self.diagnose {
            let result = super::diagnosis::document(&route);
            return invocation
                .output
                .data(&result, |_| super::diagnosis::record(&route));
        }
        invocation.output.data(&route, shown::record)
    }
}
