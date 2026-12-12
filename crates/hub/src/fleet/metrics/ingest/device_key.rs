//! The key of a device at the hub (K10 Section 15, K8 Section 12; R-750): the check of
//! the `Anima-Signature` of each daemon route, the route `POST /daemon/v1/device-key`, and the
//! keys of an enrolment and of a renewal.

mod check;
mod route;
pub(in crate::fleet::metrics) mod store;

pub(super) use check::{Signed, required, required_as, signed, verified};
pub(super) use route::routes;
