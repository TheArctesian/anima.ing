//! The part of a rollout in a push of a daemon (K8 Sections 8.1 and 8.2): what the batch said is
//! kept (`arrival`), and the answer tells the version to have (`telling`).

mod arrival;
mod telling;

pub use arrival::record_batch;
pub use telling::instruct;
