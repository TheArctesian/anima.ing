//! Pull requests, read live from GitHub and merged by the merge rule
//! (PRJ-031, PRJ-033, OD-E14, PRO-013).

mod back;
mod bulk;
mod changes;
mod graphql;
mod input;
mod linked;
mod merge;
#[cfg(test)]
mod tests;
mod views;

pub use self::linked::LivePulls;
pub(crate) use self::linked::{Progress, linked};
pub use self::views::MergeMethod;
pub(super) use self::{changes::Mutation, graphql::Query};
