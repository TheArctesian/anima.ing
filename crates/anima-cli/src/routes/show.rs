use super::documents::{RouteShow, route_show};
use super::shown;
use crate::failure::{Failure, Hint};
use crate::invocation::Invocation;

#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    /// The route's ID (`anima route list`).
    id: String,
    /// Include the observed DNS state and the Hub's first serving blocker in JSON and include transport guidance.
    #[arg(long)]
    diagnose: bool,
}

impl ShowArgs {
    /// # Errors
    /// [`Failure::NotFound`] for an unknown route; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let variables = route_show::Variables {
            id: self.id.clone(),
        };
        let route = invocation
            .hub()?
            .run::<RouteShow>(variables)
            .await?
            .application_route
            .ok_or_else(|| Failure::NotFound {
                message: format!("No route has the ID {}.", self.id),
                hint: Some(Hint::run("anima route list")),
            })?;
        if self.diagnose {
            let result = super::diagnosis::document(&route);
            return invocation
                .output
                .data(&result, |_| super::diagnosis::record(&route));
        }
        invocation.output.data(&route, shown::record)
    }
}
