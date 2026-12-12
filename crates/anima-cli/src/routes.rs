//! `anima route`: the public names of applications, served by the hub (HOST-046).

pub mod add;
pub mod check;
pub mod check_request;
pub(crate) mod diagnosis;
pub mod documents;
pub mod list;
pub mod remove;
pub mod request;
pub mod show;
pub mod shown;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum RouteCommand {
    /// List the public names of an application, or of each.
    List(list::ListArgs),
    /// Show one public name with its proof, certificate and counts.
    Show(show::ShowArgs),
    /// Add a route as an operator, or prepare a private route for browser review.
    Add(add::AddArgs),
    /// Read the exact private route request made by this credential.
    RequestStatus(request::StatusArgs),
    /// Check proof as an operator, or prepare the exact route for browser review.
    Check(check::CheckArgs),
    /// Read a scoped route check request and any retained receipt.
    CheckStatus(check_request::StatusArgs),
    /// Remove a route as the operator, or prepare and follow a scoped removal request.
    Remove(remove::RemoveArgs),
}

impl RouteCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal, an unknown route, or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Show(args) => args.run(invocation).await,
            Self::Add(args) => args.run(invocation).await,
            Self::RequestStatus(args) => args.run(invocation).await,
            Self::Check(args) => args.run(invocation).await,
            Self::CheckStatus(args) => args.run(invocation).await,
            Self::Remove(args) => args.run(invocation).await,
        }
    }
}
