//! `anima` run as a program against a scripted hub on a loopback port. The tests keep tokens in
//! the 0600 token file (`ANIMA_TOKEN_STORE=file`), never in this computer's key store.

mod basics;
mod catalogue;
mod cloud_servers;
mod containers;
mod coverage;
mod domains;
mod end_to_end;
mod fleet;
#[path = "hosting/machine.rs"]
mod hosting_machine;
#[path = "hosting/readiness.rs"]
mod hosting_readiness;
mod hosting_requests;
mod hosting_route_requests;
#[path = "hosting/threshold.rs"]
mod hosting_threshold;
mod hub_records;
mod kit;
mod mcp;
