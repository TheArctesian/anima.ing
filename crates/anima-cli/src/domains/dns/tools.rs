//! The tools for the domains and records of the connected DNS accounts (HOST-076). None connects
//! an account, because that needs a token (MCP-004), and none approves a change (MCP-005).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{change, reading};
use crate::{
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::{Access, KeyPermission},
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DnsTool {
    Accounts,
    Domains,
    Records,
    Prepare,
    Changes,
    Change,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NoInput {}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DomainsInput {
    /// One account's id or exact label. Leave it out for every account.
    account: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RecordsInput {
    /// The domain's name, for example `example.com`.
    domain: String,
    /// The account's id or exact label, only when two accounts have the domain.
    account: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ChangeInput {
    /// The id that `anima_dns_change_prepare` returned.
    id: String,
}

const READS: Access = Access::PermittedRead(KeyPermission::Dns);

const CHANGE: &str = "id, domainName, action, before and after (kind, name, value, ttl, proxied), \
     state (WAITING, EXPIRED, WRITING, DONE, FAILED or UNKNOWN), fault, byPerson (false: a program asked) and \
     expiresAt.";

impl DnsTool {
    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Accounts => Definition::new::<NoInput>(
                "anima_dns_accounts",
                READS,
                Effect::Reads,
                "Lists the operator's connected DNS accounts. Only the operator connects one, in \
                 Anima.ing or with `anima domain account connect`; never ask for a token.",
            )
            .returns(&[(
                "accounts",
                "array",
                "id, label, provider, connectedAt, and fault: why the provider refused the token.",
            )]),
            Self::Domains => Definition::new::<DomainsInput>(
                "anima_dns_domains",
                READS,
                Effect::Reads,
                "Lists every domain in the connected DNS accounts. Next: anima_dns_records.",
            )
            .returns(&[
                (
                    "domains",
                    "array",
                    "id, name, state (ACTIVE, PENDING or PAUSED), owner, account, accountLabel.",
                ),
                (
                    "unread",
                    "array",
                    "The accounts that did not answer, each with its fault.",
                ),
            ]),
            Self::Records => Definition::new::<RecordsInput>(
                "anima_dns_records",
                READS,
                Effect::Reads,
                "Lists the DNS records of one domain as the provider has them now.",
            )
            .returns(&[(
                "records",
                "array",
                "id, content (kind, name, value, ttl, proxied) and madeByAnima: only such a \
                 record can be replaced or removed.",
            )]),
            Self::Prepare => prepare_definition(),
            Self::Changes => Definition::new::<NoInput>(
                "anima_dns_changes",
                READS,
                Effect::Reads,
                "Lists the prepared DNS changes that wait for the operator's approval. Look here \
                 before you prepare one again.",
            )
            .returns(&[("changes", "array", CHANGE)]),
            Self::Change => Definition::new::<ChangeInput>(
                "anima_dns_change",
                READS,
                Effect::Reads,
                "Reads the state of a prepared DNS change.",
            )
            .returns(&[("change", "object", CHANGE)]),
        }
    }

    /// # Errors
    /// [`ToolError`] for wrong arguments, or a refusal of the hub or the provider.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Accounts => {
                parse::<NoInput>(arguments)?;
                Ok(json!({ "accounts": super::accounts(hub).await? }))
            }
            Self::Domains => {
                let input: DomainsInput = parse(arguments)?;
                let (domains, unread) = reading::list(hub, input.account.as_deref()).await?;
                Ok(json!({ "domains": domains, "unread": unread }))
            }
            Self::Records => {
                let input: RecordsInput = parse(arguments)?;
                let account = input.account.as_deref();
                let records = reading::records(hub, account, &input.domain).await?;
                Ok(json!({ "records": records }))
            }
            Self::Prepare => {
                let change = change::prepare(hub, parse(arguments)?).await?;
                Ok(json!({ "change": change }))
            }
            Self::Changes => {
                parse::<NoInput>(arguments)?;
                Ok(json!({ "changes": reading::waiting(hub).await? }))
            }
            Self::Change => {
                let input: ChangeInput = parse(arguments)?;
                Ok(json!({ "change": change::show(hub, input.id).await? }))
            }
        }
    }
}

fn prepare_definition() -> Definition {
    Definition::new::<change::Wanted>(
        "anima_dns_change_prepare",
        Access::Permitted(KeyPermission::Dns),
        Effect::Adds,
        "Prepares one exact change of a DNS record. It writes nothing. The operator \
                 approves it in Anima.ing or with `anima domain change approve ID` in 30 minutes: \
                 tell the operator the change and the ID, and never approve it yourself. Next: \
                 anima_dns_change.",
    )
    .returns(&[("change", "object", CHANGE)])
}
