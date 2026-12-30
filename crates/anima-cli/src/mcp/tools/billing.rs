//! The plan of the Anima.ing account (HM-T68). It reads the account with the sign-in of
//! `anima billing login`, never the hub (HMD-073), and starts no sign-in itself.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::billing::account::Account;
use crate::billing::{failure, plan, view};
use crate::hub::cloud::CloudError;
use crate::mcp::arguments::{json, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BillingTool {
    Plan,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanInput {}

/// The members of the answer of `anima_billing_plan`, as `view::Summary` gives them.
const PLAN: [(&str, &str, &str); 14] = [
    (
        "period",
        "string",
        "The month of the figures, YYYY-MM, in UTC.",
    ),
    ("figuresAt", "string", "The end of the counted time."),
    (
        "hubs",
        "array",
        "id, plan, charged, monthPrice (running and asleep, in the smallest unit of \
         currency; left out when not known), price (in words), paidByAnother.",
    ),
    ("awakeSeconds", "integer", "Seconds awake this month."),
    ("asleepSeconds", "integer", "Seconds asleep this month."),
    (
        "currency",
        "string",
        "The currency of the amounts; left out with no amount.",
    ),
    (
        "amount",
        "integer",
        "The amount so far, before tax; left out when none.",
    ),
    (
        "soFar",
        "string",
        "The amount in words, or why there is none.",
    ),
    (
        "estimate",
        "string",
        "The words of the estimate; left out with no amount.",
    ),
    (
        "monthlyUsage",
        "object",
        "The monthly usage, as Settings shows it; left out when the account gives \
         none. state (no_budget, open, extra, paused or unavailable), usedPercent \
         (not with no_budget or unavailable), startsAgain (YYYY-MM-DD, UTC; not with \
         unavailable), used and note (the value and the hint of Monthly usage), extra \
         (not with no_budget or unavailable: on, cap and used in the smallest unit of \
         currency, currency, words and note).",
    ),
    ("billing", "string", "How and when the account is billed."),
    ("owes", "boolean", "True when an earlier month is unpaid."),
    (
        "cardSaved",
        "boolean",
        "Whether a payment card is on file; left out when not known. The tool gives no part \
         of the card.",
    ),
    (
        "accountPage",
        "string",
        "Where the plan and the invoices are.",
    ),
];

impl BillingTool {
    pub const ALL: [Self; 1] = [Self::Plan];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Plan => Definition::new::<PlanInput>(
                "anima_billing_plan",
                Access::Read,
                Effect::Reads,
                "The plan of the operator's Anima.ing account, as Settings of a hosted hub and \
                 `anima billing` show it: each hosted hub with its plan and the price of a \
                 month, the hours awake and asleep this month, the amount so far before tax \
                 (an estimate, not a bill), the monthly usage and extra use when the account \
                 gives them, how and when the account is billed, and whether a payment card is saved. It needs \
                 the sign-in of `anima billing login` on this computer; a self-hosted hub has \
                 no plan.",
            )
            .returns(&PLAN),
        }
    }

    /// # Errors
    /// [`ToolError`] with no sign-in of the account, or when it does not answer.
    pub async fn call(
        self,
        account: Option<&Account>,
        arguments: Option<JsonObject>,
    ) -> Result<Value, ToolError> {
        let _: PlanInput = parse(arguments)?;
        let account = account.ok_or_else(|| failure(CloudError::SignedOut.into()))?;
        let answer = account.figures().await.map_err(failure)?;
        let plan = plan::parse(&answer).ok_or_else(|| failure(CloudError::Unavailable.into()))?;
        Ok(json(&view::summary(&plan).for_tool()))
    }
}
