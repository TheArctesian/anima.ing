//! The change of a bot, as the command and the MCP tool send it.

use graphql_client::{GraphQLQuery, QueryBody};
use serde_json::json;

use super::documents::{BotChange, bot_change};
use crate::hub::{Hub, HubError};

/// Sends a change of a bot. The account always goes with it, also as null for the default: when it is
/// left out, the hub keeps the account that the bot has (THR-342).
///
/// # Errors
/// As [`Hub::run`].
pub async fn send_change(
    hub: &Hub,
    variables: bot_change::Variables,
) -> Result<bot_change::ResponseData, HubError> {
    let account = json!(variables.input.account);
    let body = <BotChange as GraphQLQuery>::build_query(variables);
    let mut variables = json!(body.variables);
    variables["input"]["account"] = account;
    hub.send(&QueryBody {
        variables,
        query: body.query,
        operation_name: body.operation_name,
    })
    .await
}
