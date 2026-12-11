//! The certificates of the routes (Section 12.5, task H22): the flow `DNS-01` with doubles of the
//! authority, the zone and DNS; the zone of Cloudflare and the real authority against a server on
//! this computer; the parsers of the answers with generated input. Nothing reaches a real
//! authority, a real DNS provider or a cloud account, and no real token is used.

mod authority;
mod cloudflare;
mod delegation;
mod egress;
pub(crate) mod fakes;
mod flow;
mod jws;
mod scripted;
mod server;
mod wire;
