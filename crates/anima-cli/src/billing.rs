//! `anima billing`: the plan of the Anima.ing account, its price, the use of the month so far and
//! how and when it is billed (HM-T68). The figures come from the account, never from a hub
//! (HMD-073 in form B): the command signs in to the account with a one-time code of its own.

pub mod account;
pub mod card;
#[cfg(test)]
mod card_tests;
pub mod money;
pub mod monthly;
#[cfg(test)]
mod monthly_tests;
pub mod plan;
#[cfg(test)]
mod plan_tests;
pub mod view;

use crate::failure::{Failure, exit};
use crate::hub::cloud::CloudError;
use crate::invocation::Invocation;
use crate::output::Table;
use account::{Account, AccountError};

#[derive(Debug, clap::Args)]
pub struct BillingArgs {
    #[command(subcommand)]
    command: Option<BillingCommand>,
}

#[derive(Debug, clap::Subcommand)]
enum BillingCommand {
    /// Sign in to your Anima.ing account with a one-time code, to read the figures of its plan.
    Login {
        /// Open the page of the code without asking, when input is interactive.
        #[arg(long)]
        web: bool,
    },
    /// Forget the sign-in of the Anima.ing account on this computer.
    Logout,
}

pub const SIGNED_OUT: &str = "Sign in to your Anima.ing account to see the figures of your plan: run anima billing login. A self-hosted hub has no plan.";
pub const NO_HUB: &str = "Your Anima.ing account has no hosted hub, so it has no plan.";

/// The sign-in of the account on this computer, in the store of the hub tokens.
#[must_use]
pub fn account_of(invocation: &Invocation) -> Account {
    let lock = invocation
        .config_dir()
        .ok()
        .map(std::path::Path::to_path_buf);
    Account::new(invocation.token_store(), lock)
}

/// What a refusal of the account means to a person, and its exit code (CMD-021).
#[must_use]
pub fn failure(error: AccountError) -> Failure {
    let ended = |message: &str, status| Failure::Ended {
        message: message.to_owned(),
        status,
    };
    match error {
        AccountError::Cloud(CloudError::SignedOut) => ended(SIGNED_OUT, exit::SIGN_IN),
        AccountError::Cloud(CloudError::NoHub) => ended(NO_HUB, exit::NOT_FOUND),
        AccountError::Cloud(CloudError::Denied) => ended("The sign-in was denied.", exit::FAILURE),
        AccountError::Cloud(CloudError::Expired) => ended(
            "The sign-in code expired. Run anima billing login again.",
            exit::FAILURE,
        ),
        AccountError::Cloud(CloudError::Unavailable) => ended(
            "The figures of the plan are not available just now.",
            exit::UNAVAILABLE,
        ),
        AccountError::Store(error) => error.into(),
        AccountError::Failure(failure) => failure,
    }
}

impl BillingArgs {
    /// # Errors
    /// [`Failure`] with no sign-in of the account, or when the account does not answer.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let account = account_of(invocation);
        match self.command {
            None => show(invocation, &account).await,
            Some(BillingCommand::Login { web }) => {
                account
                    .sign_in(|code, page| {
                        crate::auth::device::show_code(invocation, web, code, page)
                    })
                    .await
                    .map_err(failure)?;
                invocation
                    .output
                    .done("Signed in to your Anima.ing account.");
                Ok(())
            }
            Some(BillingCommand::Logout) => {
                let forgot = account.forget().map_err(failure)?;
                invocation.output.note(if forgot {
                    "Signed out of your Anima.ing account on this computer."
                } else {
                    "This computer was not signed in to an Anima.ing account."
                });
                Ok(())
            }
        }
    }
}

async fn show(invocation: &Invocation, account: &Account) -> Result<(), Failure> {
    let answer = account.figures().await.map_err(failure)?;
    let plan = plan::parse(&answer).ok_or_else(|| failure(CloudError::Unavailable.into()))?;
    invocation.output.data(&view::summary(&plan), |summary| {
        let mut table = Table::record();
        for (label, value) in view::rows(summary) {
            table.pair(&label, value);
        }
        table
    })
}
