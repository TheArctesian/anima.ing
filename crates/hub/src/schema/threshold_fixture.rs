//! Exact scoped threshold fixtures. The shipping Hub refuses their authority.

mod authority;
#[cfg(any(test, feature = "test-support"))]
mod evaluating;
mod issuance;
mod limits;
mod read;

#[cfg(any(test, feature = "test-support"))]
pub use evaluating::{FixtureThresholdError, evaluate_threshold_fixture};
pub(super) use issuance::issuer;
pub(super) use limits::{Limits, ProjectionBudget};
pub(super) use read::DeviceThresholdAlertsQuery as Query;
