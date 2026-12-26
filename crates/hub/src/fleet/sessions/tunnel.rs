//! The tunnel between the operator's client and guacd for RDP and VNC sessions (K4, GW-010
//! to GW-015, HUB-002).

mod arguments;
pub(super) mod direct;
mod guacd;
mod opening;
mod policy;
mod relaying;
mod route;
#[cfg(test)]
mod tests;

pub use route::tunnel_router;
