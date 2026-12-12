//! Exact scoped threshold fixtures. The shipping Hub refuses their authority.

mod authority;
#[cfg(any(test, feature = "test-support"))]
mod evaluating;
mod read;

#[cfg(any(test, feature = "test-support"))]
pub use evaluating::{FixtureThresholdError, evaluate_threshold_fixture};
pub(super) use read::Query;
