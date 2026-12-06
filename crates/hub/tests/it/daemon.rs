//! The Anima daemon's enrolment, tokens, renewal and pushes through the hub's routes (K8,
//! MET-011 to MET-018, R-092, R-098, R-122).

pub(crate) mod batches;
mod device_screen;
mod enrolment;
mod gpus;
pub(crate) mod harness;
mod last_batch;
mod phone_selection;
mod push;
mod refusals;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod remote_threads;
mod renewal;
mod revocation;
mod secrecy;
mod series;
mod surfaces;
