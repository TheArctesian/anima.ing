//! The cloud tool set: reads of the Anima.ing account that an agent turns on by name. The
//! account reads come first, then the cloud places of a catalogue entry (HOST-061).

use rmcp::model::JsonObject;
use serde_json::Value;

use crate::billing::account::Account;
use crate::catalogue::cloud::CloudPlacesTool;
use crate::cloud::CloudTool;
use crate::hub::Hub;
use crate::mcp::definition::Definition;
use crate::mcp::outcome::ToolError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudRead {
    Account(CloudTool),
    /// `anima_catalogue_cloud`: it reads the entry from the hub, then the offers of the account.
    Places(CloudPlacesTool),
}

impl CloudRead {
    pub fn all() -> impl Iterator<Item = Self> {
        (CloudTool::ALL.into_iter().map(Self::Account)).chain([Self::Places(CloudPlacesTool)])
    }

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Account(tool) => tool.definition(),
            Self::Places(tool) => tool.definition(),
        }
    }

    /// # Errors
    /// [`ToolError`] for wrong arguments, a missing sign-in, or a refusal of the hub or the
    /// account service.
    pub async fn call(
        self,
        hub: &Hub,
        account: Option<&Account>,
        arguments: Option<JsonObject>,
    ) -> Result<Value, ToolError> {
        match self {
            Self::Account(tool) => tool.call(account, arguments).await,
            Self::Places(tool) => tool.call(hub, account, arguments).await,
        }
    }
}
