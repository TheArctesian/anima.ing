//! The integration tests of the hub.
//! The release form of the whole schema needs the same limit as the crate (`src/lib.rs`).
#![recursion_limit = "256"]

mod acceptance;
mod agent_usage;
mod api_keys;
mod bearer;
mod bench;
mod bots;
mod browser;
mod builds;
mod catalogue;
mod checks;
mod cloud_servers;
mod compute;
mod containers;
mod contract;
mod credentials;
mod daemon;
mod devices;
mod dns_accounts;
mod edge;
mod events;
mod extensions;
mod files;
mod graphql;
mod hosting_requests;
mod hub;
mod jobs;
mod link;
mod links;
mod listening;
#[path = "transport/local_socket.rs"]
mod local_socket;
mod locations;
mod login;
mod logs;
mod maintenance;
mod metrics;
mod model_gateway;
mod networks;
mod notifications;
mod operator;
#[path = "os_updates/confirmation.rs"]
mod os_updates;
mod places;
mod projects;
mod reminders;
mod retention;
mod route_transitions;
mod sessions;
mod sources;
mod start;
mod timeline;
mod tokens;
mod totp;
mod transport;
mod trust;
#[path = "updates/plan.rs"]
mod updates;
mod vpn;
mod web_client;
mod web_interfaces;
mod wiring;
mod workstreams;
