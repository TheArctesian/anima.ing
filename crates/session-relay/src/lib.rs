//! The relay of a remote display session between the client and the gateway (K4 Section 4). The hub
//! runs it for a session through the hub, and the shown device for a direct session (K4 Section 15),
//! so both apply the same rules (DRS-009).
//!
//! Nothing here logs, and no end holds a value of a peer (LOG-007, RA-008).

pub mod control;
mod ending;
mod handshake;
mod link;
mod policy;
mod quality;
mod quiet;
mod relay;
mod request;
#[cfg(test)]
mod tests;
mod ticket;

pub use ending::{CLIENT_IDLE, CLOSE_WAIT, Cause, Detail, End, unreadable};
pub use handshake::{Connected, Fault, PASS_THROUGH, handshake};
pub use link::{GATEWAY_SILENCE, Session, Timing, close, leave_gateway, relay};
pub use policy::{AskedPicture, Desktop, Picture, Policy, Transfer};
pub use quality::{ClientReport, GatewayLag};
pub use quiet::Quiet;
pub use relay::certificate_changed;
pub use request::{asked, offering, token_in};
pub use ticket::{TOKEN_BYTES, TicketHash};
