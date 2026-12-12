//! A canonical, closed threshold change for inert preparation and separate browser approval.

use async_graphql::{ID, InputObject, OneofObject};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    api_errors::FieldError,
    fleet::checks::thresholds::proposal::{
        Change, Criteria, DeviceThresholdMetric, ExactRule, Proposal,
    },
};

#[derive(InputObject)]
pub(super) struct DeviceThresholdProposalInput {
    device_id: ID,
    request_id: ID,
    change: DeviceThresholdChangeInput,
}

#[derive(OneofObject)]
enum DeviceThresholdChangeInput {
    Create(DeviceThresholdCreateInput),
    Update(DeviceThresholdUpdateInput),
    Mute(DeviceThresholdMuteInput),
    ClearMute(DeviceThresholdExactRuleInput),
}

#[derive(InputObject)]
struct DeviceThresholdCreateInput {
    metric: DeviceThresholdMetric,
    threshold_basis_points: i32,
    destination_ids: Vec<ID>,
}

#[derive(InputObject)]
struct DeviceThresholdUpdateInput {
    rule: DeviceThresholdExactRuleInput,
    threshold_basis_points: i32,
    destination_ids: Vec<ID>,
}

#[derive(InputObject)]
struct DeviceThresholdMuteInput {
    rule: DeviceThresholdExactRuleInput,
    until: DateTime<Utc>,
}

#[derive(InputObject)]
struct DeviceThresholdExactRuleInput {
    rule_id: ID,
    expected_revision: ID,
}

impl DeviceThresholdProposalInput {
    pub(super) fn canonical(self) -> Result<Proposal, FieldError> {
        let change = match self.change {
            DeviceThresholdChangeInput::Create(input) => Change::Create {
                metric: input.metric,
                criteria: criteria(input.threshold_basis_points, &input.destination_ids)?,
            },
            DeviceThresholdChangeInput::Update(input) => Change::Update {
                rule: input.rule.canonical()?,
                criteria: criteria(input.threshold_basis_points, &input.destination_ids)?,
            },
            DeviceThresholdChangeInput::Mute(input) => Change::Mute {
                rule: input.rule.canonical()?,
                until: input.until,
            },
            DeviceThresholdChangeInput::ClearMute(rule) => Change::ClearMute(rule.canonical()?),
        };
        Ok(Proposal {
            device: canonical_uuid(&self.device_id, "deviceId")?.into(),
            caller_request_id: canonical_uuid(&self.request_id, "requestId")?,
            change,
        })
    }
}

impl DeviceThresholdExactRuleInput {
    fn canonical(&self) -> Result<ExactRule, FieldError> {
        Ok(ExactRule {
            id: canonical_uuid(&self.rule_id, "ruleId")?,
            revision: canonical_uuid(&self.expected_revision, "expectedRevision")?,
        })
    }
}

pub(super) fn canonical_uuid(value: &ID, field: &'static str) -> Result<Uuid, FieldError> {
    value
        .parse::<Uuid>()
        .ok()
        .filter(|id| !id.is_nil() && id.to_string() == value.as_str())
        .ok_or_else(|| FieldError::new(field, "Enter an exact UUID."))
}

fn criteria(threshold_basis_points: i32, destination_ids: &[ID]) -> Result<Criteria, FieldError> {
    if !(1..=10_000).contains(&threshold_basis_points) {
        return Err(FieldError::new(
            "thresholdBasisPoints",
            "Choose a threshold greater than zero and no higher than 100 percent.",
        ));
    }
    if destination_ids.len() > 8 {
        return Err(FieldError::new(
            "destinationIds",
            "Choose at most eight destinations.",
        ));
    }
    let mut destination_ids: Vec<_> = destination_ids
        .iter()
        .map(|id| canonical_uuid(id, "destinationIds"))
        .collect::<Result<_, _>>()?;
    destination_ids.sort_unstable();
    if destination_ids.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(FieldError::new(
            "destinationIds",
            "Choose each destination once.",
        ));
    }
    Ok(Criteria {
        threshold_basis_points,
        destination_ids,
    })
}
