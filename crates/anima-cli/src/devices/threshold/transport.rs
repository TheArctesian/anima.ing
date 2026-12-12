//! The same exact threshold documents serve CLI and MCP.

use graphql_client::GraphQLQuery;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    failure::{Failure, exit},
    hub::{Hub, scalars::DateTime},
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/threshold/list.graphql",
    response_derives = "Debug, Serialize"
)]
struct DeviceThresholdList;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/threshold/prepare.graphql",
    response_derives = "Debug, Serialize",
    skip_serializing_none
)]
struct DeviceThresholdPrepare;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/threshold/status.graphql",
    response_derives = "Debug, Serialize"
)]
struct DeviceThresholdStatus;

#[derive(Clone, Copy, Debug, clap::ValueEnum, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Metric {
    Cpu,
    Memory,
}

#[derive(Debug, clap::Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExistingRule {
    /// Exact threshold rule UUID.
    #[schemars(with = "String")]
    pub(crate) rule: Uuid,
    /// Revision last read from this device's rule.
    #[arg(long = "expected-revision")]
    #[schemars(with = "String")]
    pub(crate) revision: Uuid,
}

#[derive(Debug, clap::Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Criteria {
    /// One hundredth of a percentage point; 7500 means 75%.
    #[arg(long, value_parser = clap::value_parser!(i64).range(1..=10_000))]
    #[schemars(range(min = 1, max = 10000))]
    pub(crate) threshold_basis_points: i64,
    /// Exact disposable destination UUID; use the flag again for each destination.
    #[arg(long = "destination")]
    #[serde(default)]
    #[schemars(with = "Vec<String>", length(max = 8))]
    pub(crate) destination_ids: Vec<Uuid>,
}

#[derive(Debug, clap::Subcommand, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, tag = "operation")]
pub enum Change {
    /// Prepare a new CPU or memory rule for independent Browser review.
    Create {
        #[arg(long, value_enum)]
        metric: Metric,
        #[command(flatten)]
        criteria: Criteria,
    },
    /// Prepare a threshold or destination change at an exact existing revision.
    Update {
        #[command(flatten)]
        rule: ExistingRule,
        #[command(flatten)]
        criteria: Criteria,
    },
    /// Prepare a temporary delivery mute, leaving sampling and incident state intact.
    Mute {
        #[command(flatten)]
        rule: ExistingRule,
        /// Absolute RFC 3339 mute deadline in the next 24 hours.
        #[arg(long)]
        #[schemars(with = "String")]
        until: chrono::DateTime<chrono::Utc>,
    },
    /// Prepare a request to clear the existing mute.
    ClearMute {
        #[command(flatten)]
        rule: ExistingRule,
    },
}

pub(crate) async fn list(hub: &Hub, device: Uuid) -> Result<Observation, Failure> {
    require_uuid(device)?;
    let result = hub
        .run::<DeviceThresholdList>(device_threshold_list::Variables {
            device_id: device.to_string(),
        })
        .await?;
    Ok(Observation {
        device_id: device,
        alerts: result.device_threshold_alerts,
    })
}

pub(crate) async fn prepare(
    hub: &Hub,
    (device, caller_id): (Uuid, Uuid),
    change: Change,
) -> Result<Value, Failure> {
    require_uuid(device)?;
    require_uuid(caller_id)?;
    let operation = change.operation();
    let result = hub
        .run::<DeviceThresholdPrepare>(device_threshold_prepare::Variables {
            input: device_threshold_prepare::DeviceThresholdProposalInput {
                device_id: device.to_string(),
                request_id: caller_id.to_string(),
                change: change.into_input()?,
            },
        })
        .await?;
    project(
        result.prepare_device_threshold_change,
        ("deviceId", device),
        Some(operation),
    )
}

pub(crate) async fn status(hub: &Hub, id: Uuid) -> Result<Value, Failure> {
    require_uuid(id)?;
    let result = hub
        .run::<DeviceThresholdStatus>(device_threshold_status::Variables { id: id.to_string() })
        .await?;
    project(result.device_threshold_change, ("id", id), None)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Observation {
    pub(crate) device_id: Uuid,
    pub(crate) alerts: Vec<device_threshold_list::DeviceThresholdListDeviceThresholdAlerts>,
}

impl Change {
    fn operation(&self) -> &'static str {
        match self {
            Self::Create { .. } => "CREATE",
            Self::Update { .. } => "UPDATE",
            Self::Mute { .. } => "MUTE",
            Self::ClearMute { .. } => "CLEAR_MUTE",
        }
    }

    fn into_input(self) -> Result<device_threshold_prepare::DeviceThresholdChangeInput, Failure> {
        use device_threshold_prepare as input;
        Ok(match self {
            Self::Create { metric, criteria } => {
                let (threshold_basis_points, destination_ids) = criteria.into_input()?;
                input::DeviceThresholdChangeInput::Create(input::DeviceThresholdCreateInput {
                    metric: match metric {
                        Metric::Cpu => input::DeviceThresholdMetric::CPU,
                        Metric::Memory => input::DeviceThresholdMetric::MEMORY,
                    },
                    threshold_basis_points,
                    destination_ids,
                })
            }
            Self::Update { rule, criteria } => {
                let (threshold_basis_points, destination_ids) = criteria.into_input()?;
                input::DeviceThresholdChangeInput::Update(input::DeviceThresholdUpdateInput {
                    rule: rule.into_input()?,
                    threshold_basis_points,
                    destination_ids,
                })
            }
            Self::Mute { rule, until } => {
                input::DeviceThresholdChangeInput::Mute(input::DeviceThresholdMuteInput {
                    rule: rule.into_input()?,
                    until: until.to_rfc3339(),
                })
            }
            Self::ClearMute { rule } => {
                input::DeviceThresholdChangeInput::ClearMute(rule.into_input()?)
            }
        })
    }
}

impl ExistingRule {
    fn into_input(
        self,
    ) -> Result<device_threshold_prepare::DeviceThresholdExactRuleInput, Failure> {
        require_uuid(self.rule)?;
        require_uuid(self.revision)?;
        Ok(device_threshold_prepare::DeviceThresholdExactRuleInput {
            rule_id: self.rule.to_string(),
            expected_revision: self.revision.to_string(),
        })
    }
}

impl Criteria {
    fn into_input(mut self) -> Result<(i64, Vec<String>), Failure> {
        self.destination_ids.sort_unstable();
        if !(1..=10_000).contains(&self.threshold_basis_points)
            || self.destination_ids.len() > 8
            || self.destination_ids.iter().any(Uuid::is_nil)
            || self
                .destination_ids
                .windows(2)
                .any(|pair| pair[0] == pair[1])
        {
            return Err(Failure::Usage {
                message: "Choose a threshold from 1 to 10000 basis points and at most eight distinct destination UUIDs.".into(),
                hint: None,
            });
        }
        Ok((
            self.threshold_basis_points,
            self.destination_ids
                .into_iter()
                .map(|id| id.to_string())
                .collect(),
        ))
    }
}

fn project(
    result: impl Serialize,
    (field, expected): (&str, Uuid),
    operation: Option<&str>,
) -> Result<Value, Failure> {
    let bad = || Failure::Ended {
        message: "The Hub did not return that exact threshold request.".into(),
        status: exit::UNAVAILABLE,
    };
    let mut receipt = serde_json::to_value(result).map_err(|_| bad())?;
    let id = exact_reply_id(&receipt["id"]).ok_or_else(bad)?;
    let device = exact_reply_id(&receipt["deviceId"]).ok_or_else(bad)?;
    if exact_reply_id(&receipt[field]) != Some(expected)
        || operation.is_some_and(|expected| receipt["operation"].as_str() != Some(expected))
    {
        return Err(bad());
    }
    if receipt["state"] == "PENDING" {
        receipt["reviewPath"] = format!("/hosting/machines/{device}/thresholds/review/{id}").into();
    }
    Ok(receipt)
}

fn exact_reply_id(value: &Value) -> Option<Uuid> {
    let text = value.as_str()?;
    let uuid = Uuid::parse_str(text).ok()?;
    (!uuid.is_nil() && uuid.to_string() == text).then_some(uuid)
}

fn require_uuid(id: Uuid) -> Result<(), Failure> {
    if id.is_nil() {
        return Err(Failure::Usage {
            message: "Choose an exact nonzero UUID.".into(),
            hint: None,
        });
    }
    Ok(())
}
