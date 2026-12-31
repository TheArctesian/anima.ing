//! The account of a bot (THR-342, TH255): `--account` and `--default-account`. A bot with neither uses
//! the default account of its program, so a person with one account never chooses.

use serde_json::{Map, Value, json};

use crate::agent_accounts::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, Default, clap::Args)]
pub struct AccountFlags {
    /// The account of the hub that a run on the hub uses, by ID or label (see `anima code account
    /// list`); left out, the default of the program.
    #[arg(long, conflicts_with_all = ["device", "folder"])]
    account: Option<String>,
    /// Use the default account of the program again.
    #[arg(long, conflicts_with = "account")]
    default_account: bool,
}

impl AccountFlags {
    pub(super) const fn is_empty(&self) -> bool {
        self.account.is_none() && !self.default_account
    }

    /// Lays the flags over the definition `input`, whose program was `before`.
    ///
    /// # Errors
    /// As [`resolve`].
    pub(super) async fn lay(
        &self,
        invocation: &Invocation,
        before: &Value,
        input: &mut Value,
    ) -> Result<(), Failure> {
        let named = match &self.account {
            Some(account) => {
                Some(resolve(&invocation.hub()?, input["program"].as_str(), account).await?)
            }
            None => None,
        };
        if let Value::Object(fields) = input {
            if let Some(id) = named {
                fields.insert("account".to_owned(), json!(id));
            } else if self.default_account || outdated(before, fields) {
                fields.insert("account".to_owned(), Value::Null);
            }
        }
        Ok(())
    }
}

/// Whether the account that `definition` still names cannot apply: it is one of a different program,
/// or the bot runs on a computer now, which uses its own sign-in.
#[must_use]
pub fn outdated(before: &Value, definition: &Map<String, Value>) -> bool {
    definition.get("program") != Some(before)
        || definition.get("place").is_some_and(Value::is_object)
}
