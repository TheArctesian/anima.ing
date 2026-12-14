//! Exact scoped threshold fixtures. The shipping Hub refuses their authority.

mod approval;
mod authority;
#[cfg(any(test, feature = "test-support"))]
mod evaluating;
mod input;
mod issuance;
mod limits;
mod prepare;
mod read;
mod receipt;

use async_graphql::MergedObject;

#[derive(MergedObject, Default)]
pub(super) struct DeviceThresholdQueries(
    read::DeviceThresholdAlertsQuery,
    receipt::DeviceThresholdReceiptQuery,
    approval::DeviceThresholdReviewQuery,
);

#[derive(MergedObject, Default)]
pub(super) struct DeviceThresholdMutations(
    prepare::DeviceThresholdPrepareMutation,
    approval::DeviceThresholdApprovalMutation,
);

pub(super) use approval::ReviewTime;
#[cfg(any(test, feature = "test-support"))]
pub use evaluating::{FixtureThresholdError, evaluate_threshold_fixture};
pub(super) use issuance::issuer;
pub(super) use limits::{Limits, ProjectionBudget};
