//! The tools for several servers in one order (CVM-034).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use super::account;
use super::server::{
    End, Order,
    several::{self, Confirmed},
};
use super::server_tools::{CHANGES, READS, SizeInput};
use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse};
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeveralTool {
    Plan,
    Create,
    Order,
    Retry,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PlanInput {
    /// The account's id or exact label.
    account: String,
    /// The base of the names: web gives web-1, web-2 and so on, the lowest numbers that are free.
    name: String,
    /// How many servers, 1 to 10.
    count: i64,
    /// The id of a location of `anima_cloud_account_options`.
    location: String,
    /// The id of a type of that location. Leave it out only for a provider with sizedByHand.
    #[serde(rename = "type")]
    kind: Option<String>,
    /// Only for a provider with sizedByHand (Proxmox).
    size: Option<SizeInput>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateInput {
    /// The account's id or exact label.
    account: String,
    /// The `order` of the plan.
    order: String,
    /// The `names` of the plan.
    names: Vec<String>,
    /// The `monthly` of the plan, as the operator confirmed it. Leave it out only when the plan
    /// has none.
    monthly: Option<f64>,
    /// The location of the plan.
    location: String,
    /// The id of an image of that location.
    image: String,
    /// The type of the plan.
    #[serde(rename = "type")]
    kind: Option<String>,
    /// The size of the plan.
    size: Option<SizeInput>,
    /// Ids of SSH keys of the account.
    #[serde(default)]
    ssh_keys: Vec<String>,
    /// The hub deletes each server with its disk after this many hours, 1 to 8760.
    delete_after_hours: Option<i64>,
    /// The hub deletes a server after this many idle minutes, 30 to 4320: under 5 percent of the
    /// processor and no session, job or agent. A server that waits for visitors is idle too.
    idle_minutes: Option<i64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OrderInput {
    /// The id of the order.
    order: String,
}

const LINES: &str = "id, monthly, account and lines: name, state (WAITING, ORDERED or REFUSED), \
                     the server with its state, and the fault of a refused one.";

impl SeveralTool {
    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Plan => Definition::new::<PlanInput>(
                "anima_cloud_servers_plan",
                READS,
                Effect::Reads,
                "Says what several servers of one kind in the operator's own cloud account are called and \
                 cost, and whether the limits of the account allow them. It orders nothing.",
            )
            .returns(&[(
                "plan",
                "object",
                "order, names, monthlyEach and monthly (before tax, null when the provider does not \
                 say it), refusal, and account with currency and monthlyLimit.",
            )]),
            Self::Create => Definition::new::<CreateInput>(
                "anima_cloud_servers_create",
                CHANGES,
                Effect::Adds,
                "Rents the servers of a plan. Each installs Anima.ing and becomes a device in some \
                 minutes. They cost the operator money until they are deleted: before you call this, \
                 tell the operator the number, the type, the location, the price of each and the exact \
                 total of anima_cloud_servers_plan, and get a yes for that total. When the account has \
                 no monthlyLimit, say that the operator can set one. The hub makes none of them when \
                 they pass a limit; do not work around it. Follow them with anima_cloud_servers_order. \
                 After an error, send exactly the same input again: the same order never makes a server \
                 twice.",
            )
            .returns(&[("order", "object", LINES)]),
            Self::Order => Definition::new::<OrderInput>(
                "anima_cloud_servers_order",
                READS,
                Effect::Reads,
                "Shows which servers of an order were made and which were not, with the reason. A \
                 REFUSED one costs nothing.",
            )
            .returns(&[("order", "object", LINES)]),
            Self::Retry => Definition::new::<OrderInput>(
                "anima_cloud_servers_retry",
                CHANGES,
                Effect::Adds,
                "Orders the REFUSED servers of an order again, at the price that the operator \
                 confirmed. It never orders a server that was sent before. Tell the operator the \
                 reason of the refusal first, and get a yes.",
            )
            .returns(&[("order", "object", LINES)]),
        }
    }

    /// # Errors
    /// [`ToolError`] for wrong arguments, or a refusal of the hub or the provider.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        let (name, answer) = match self {
            Self::Plan => ("plan", plan(hub, parse(arguments)?).await?),
            Self::Create => ("order", create(hub, parse(arguments)?).await?),
            Self::Order => {
                let input: OrderInput = parse(arguments)?;
                ("order", json(&several::read(hub, input.order).await?))
            }
            Self::Retry => {
                let input: OrderInput = parse(arguments)?;
                ("order", json(&several::retry(hub, input.order).await?))
            }
        };
        Ok(Value::Object(object([(name, answer)])))
    }
}

/// An order with only a place and a size.
fn kind(name: String, location: String, size: (Option<String>, Option<SizeInput>)) -> Order {
    let (kind, by_hand) = size;
    Order {
        name,
        location,
        image: String::new(),
        kind,
        cores: by_hand.as_ref().map(|size| size.cores),
        memory_mb: by_hand.as_ref().map(|size| size.memory_mb),
        disk_gb: by_hand.as_ref().map(|size| size.disk_gb),
        ssh_keys: Vec::new(),
        end: End::default(),
    }
}

async fn plan(hub: &Hub, input: PlanInput) -> Result<Value, ToolError> {
    let account = account::find(hub, Some(&input.account)).await?;
    let order = kind(input.name, input.location, (input.kind, input.size));
    let plan = several::plan(hub, account.id, (&order, input.count)).await?;
    Ok(json(&plan))
}

async fn create(hub: &Hub, input: CreateInput) -> Result<Value, ToolError> {
    let account = account::find(hub, Some(&input.account)).await?;
    let order = Order {
        image: input.image,
        ssh_keys: input.ssh_keys,
        end: End {
            delete_after_hours: input.delete_after_hours,
            idle_minutes: input.idle_minutes,
        },
        ..kind(String::new(), input.location, (input.kind, input.size))
    };
    let confirmed = Confirmed {
        order: input.order,
        names: input.names,
        monthly: input.monthly,
    };
    Ok(json(
        &several::send(hub, account.id, (order, confirmed)).await?,
    ))
}
