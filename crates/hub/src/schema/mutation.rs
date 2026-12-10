//! The root `Mutation`, merged in groups of domains (CQ-033, K3).
//!
//! async-graphql resolves a field of a merged object by trying each member in turn, one stack
//! frame for each member it passes. One flat list of every domain's mutations overflowed the
//! 2 MiB stack of a test thread in a debug build; a group of groups keeps the depth near the
//! size of the largest group.

use async_graphql::MergedObject;

use crate::{
    engine::{extensions, files, links, locations, places, reminders, sealed_records, sources},
    fleet::{
        access, agent_threads, bots, builds, checks, compute, credentials, devices, link,
        maintenance, metrics, notifications, os_updates, retention, sessions, trust, vpn,
        web_interfaces,
    },
    work::{catalogue, containers, jobs, projects, routes},
};

use super::{DeviceRemoval, TokenRevocation};

#[derive(MergedObject, Default)]
pub struct Mutation(
    AgentMutations,
    ComputeMutations,
    DeviceMutations,
    FleetMutations,
    WorkMutations,
    EngineMutations,
);

/// Agent threads, their sessions and the bots of Code.
#[derive(MergedObject, Default)]
pub struct AgentMutations(
    agent_threads::managed::provider_login::Mutation,
    agent_threads::managed::graphql::Mutation,
    agent_threads::provisioning::graphql::Mutation,
    agent_threads::graphql::RemoteMutation,
    agent_threads::graphql::SessionStartMutation,
    agent_threads::sessions::graphql::Mutation,
    bots::graphql::Mutation,
    bots::graphql::sign_ins::Mutation,
    bots::graphql::by_hand::Mutation,
    bots::graphql::sign_in_copy::Mutation,
);

/// Builds, models and the compute of the nodes.
#[derive(MergedObject, Default)]
pub struct ComputeMutations(
    builds::graphql::Mutation,
    builds::graphql::BuilderMutation,
    compute::graphql::Mutation,
    compute::model_key::graphql::Mutation,
    compute::model_address::operator::Mutation,
    compute::library::graphql::Mutation,
    compute::model_search::graphql::Mutation,
    compute::copies::graphql::Mutation,
    compute::copies::graphql::ValidationMutation,
);

/// Devices, their leases and the ways to reach them: links, sessions, the VPN and web interfaces.
#[derive(MergedObject, Default)]
pub struct DeviceMutations(
    jobs::device_work::graphql::Mutation,
    devices::graphql::Mutation,
    devices::graphql::screen_sharing::ScreenSharingMutation,
    DeviceRemoval,
    link::graphql::Mutation,
    link::graphql::HostedMutation,
    link::graphql::ComputerMutation,
    sessions::graphql::Mutation,
    sessions::FilesMutation,
    sessions::WakeMutation,
    trust::graphql::Mutation,
    vpn::graphql::Mutation,
    vpn::graphql::RouteMutation,
    web_interfaces::graphql::Mutation,
);

/// Access, checks, credentials and the watch over the fleet.
#[derive(MergedObject, Default)]
pub struct FleetMutations(
    os_updates::graphql::Mutation,
    access::graphql::Mutation,
    checks::graphql::Mutation,
    credentials::graphql::Mutation,
    maintenance::graphql::Mutation,
    metrics::graphql::Mutation,
    TokenRevocation,
    notifications::graphql::Mutation,
    retention::graphql::Mutation,
);

/// Projects, their jobs, containers, routes and the catalogue.
#[derive(MergedObject, Default)]
pub struct WorkMutations(
    catalogue::graphql::Mutation,
    containers::graphql::Mutation,
    projects::graphql::Mutation,
    jobs::graphql::Mutation,
    routes::graphql::Mutation,
);

/// The engine: extensions, links, places, sources, files, locations, reminders and sealed records.
#[derive(MergedObject, Default)]
pub struct EngineMutations(
    extensions::graphql::Mutation,
    links::graphql::Mutation,
    places::graphql::Mutation,
    sources::graphql::Mutation,
    sources::graphql::GithubConnectMutation,
    files::graphql::Mutation,
    files::graphql::ProposalMutation,
    locations::graphql::Mutation,
    reminders::graphql::Mutation,
    sealed_records::graphql::Mutation,
);
