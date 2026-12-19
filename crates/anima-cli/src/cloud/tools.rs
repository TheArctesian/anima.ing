use super::{Query, Read, Status, for_agent};
use crate::{
    billing::{account::Account, failure},
    hub::cloud::CloudError,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};
use rmcp::model::JsonObject;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudTool {
    Resources,
    Status,
}
impl CloudTool {
    pub const ALL: [Self; 2] = [Self::Resources, Self::Status];
    #[must_use]
    pub fn definition(self) -> Definition {
        match self{
            Self::Resources=>Definition::new::<Query>("anima_cloud_resources",Access::Read,Effect::Reads,
                "Discover account capacity for managed, owned or byoc infrastructure. Use offer and revision together to recheck. Monthly estimates do not grant spending authority. Requires anima billing login and explicit selection of the cloud toolset.")
                .returns(&[("version","integer","Contract version."),("reason","string","Availability or refusal reason."),("can_order","boolean","Always false."),("offers","array","Eligible machines and resource limits.")])
                .returns_nullable("revision","string","Inventory revision.")
                .returns_nullable("observed_at","integer","Observation time in Unix seconds.")
                .returns_nullable("expires_at","integer","Expiry in Unix seconds."),
            Self::Status=>Definition::new::<Status>("anima_cloud_status",Access::Read,Effect::Reads,
                "Follow an existing Anima Cloud order by its exact request ID using the local Anima account sign-in. Returns no peer key, approval or credentials.")
                .returns(&[("version","integer","Contract version."),("state","string","Order state."),("remove_at","integer","Removal deadline in Unix seconds."),("settlement","string","Settlement state.")])
                .returns_nullable("compute_cents","integer","Confirmed compute amount in USD cents."),
        }
    }
    /// # Errors
    /// Refuses invalid filters, missing operator sign-in and unverified receipts.
    pub async fn call(
        self,
        account: Option<&Account>,
        args: Option<JsonObject>,
    ) -> Result<Value, ToolError> {
        let read = match self {
            Self::Resources => Read::Resources(parse(args)?),
            Self::Status => Read::Status(parse(args)?),
        };
        let account = account.ok_or_else(|| failure(CloudError::SignedOut.into()))?;
        let fetched = read.fetch(account).await;
        match read {
            Read::Resources(_) => fetched.map_err(for_agent),
            Read::Status(_) => Ok(fetched?),
        }
    }
}
