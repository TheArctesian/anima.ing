//! The root `Query` and `Mutation`, each a merge of groups of the domains' roots (CQ-033, K3).
//!
//! A merged object tries its members one after the other, one stack frame for each member, so a
//! flat root of some fifty members is as deep as the stack of a debug test thread. A merge of
//! groups is only as deep as the number of groups and the largest group. Each group is a run of
//! consecutive members, named by its first and its last domain: the fields keep their order and
//! the SDL does not change.

use async_graphql::MergedObject;

use super::{CloudServerRemoval, DeviceRemoval, TokenRevocation};
use crate::{
    engine::{
        extensions, files, links, locations, places, reminders, sealed_records, sources, timeline,
    },
    fleet::{
        access, agent_threads, agent_usage, bots, builds, checks, cloud_servers, compute,
        credentials, devices, events, link, maintenance, metrics, model_gateway, notifications,
        os_updates, retention, rollout, sessions, trust, vpn, web_interfaces,
    },
    work::{catalogue, containers, domains, hosting, jobs, projects, routes, workstreams},
};

#[derive(MergedObject, Default)]
pub struct Query(
    OsUpdatesToBuildsQuery,
    CatalogueToDomainsQuery,
    DevicesToWorkstreamsQuery,
    JobsToVpnQuery,
    FilesToSealedRecordsQuery,
);

#[derive(MergedObject, Default)]
struct OsUpdatesToBuildsQuery(
    os_updates::graphql::Query,
    access::graphql::Query,
    agent_threads::graphql::Query,
    agent_threads::graphql::HistoryQuery,
    agent_threads::managed::graphql::Query,
    agent_threads::provisioning::graphql::Query,
    agent_threads::graphql::RemoteQuery,
    agent_threads::terms::graphql::Query,
    agent_threads::sessions::graphql::Query,
    agent_usage::graphql::Query,
    agent_usage::graphql::SessionsQuery,
    bots::graphql::Queries,
    builds::graphql::Query,
);

#[derive(MergedObject, Default)]
struct CatalogueToDomainsQuery(
    catalogue::graphql::Query,
    compute::library::graphql::Query,
    compute::model_search::graphql::Query,
    compute::copies::graphql::Query,
    compute::copies::graphql::ValidationQuery,
    checks::graphql::Query,
    cloud_servers::graphql::Query,
    cloud_servers::graphql::ImportQuery,
    cloud_servers::graphql::SeveralQuery,
    compute::graphql::Query,
    compute::model_key::graphql::Query,
    compute::model_address::operator::Query,
    containers::graphql::Query,
    containers::graphql::SkipsQuery,
    credentials::graphql::Query,
    domains::graphql::Query,
    domains::graphql::ingress::Query,
    domains::dns::graphql::Query,
    model_gateway::graphql::Query,
);

#[derive(MergedObject, Default)]
struct DevicesToWorkstreamsQuery(
    devices::graphql::Query,
    events::graphql::Query,
    extensions::graphql::Query,
    link::graphql::Query,
    link::graphql::RelayQuery,
    links::graphql::Query,
    maintenance::graphql::Query,
    metrics::graphql::Query,
    super::threshold_fixture::DeviceThresholdQueries,
    notifications::graphql::Query,
    places::graphql::Query,
    projects::graphql::Query,
    workstreams::graphql::Query,
);

#[derive(MergedObject, Default)]
struct JobsToVpnQuery(
    hosting::graphql::Query,
    hosting::catalogue_overrides::Query,
    hosting::graphql::RouteRequestQuery,
    hosting::graphql::RouteRemovalQuery,
    hosting::graphql::route_check::Query,
    jobs::graphql::Query,
    routes::graphql::Query,
    retention::graphql::Query,
    sessions::graphql::Query,
    sources::graphql::Query,
    sources::graphql::GithubConnectQuery,
    timeline::graphql::Query,
    vpn::graphql::Query,
);

#[derive(MergedObject, Default)]
struct FilesToSealedRecordsQuery(
    crate::life::belongings::library::graphql::Query,
    files::graphql::Query,
    files::graphql::ProposalQuery,
    locations::graphql::Query,
    reminders::graphql::Query,
    rollout::graphql::Query,
    sealed_records::graphql::Query,
);

#[derive(MergedObject, Default)]
pub struct Mutation(
    AgentThreadsToBotsMutation,
    BuildsToComputeMutation,
    ContainersToLinksMutation,
    MaintenanceToSessionsMutation,
    SourcesToSealedRecordsMutation,
);

#[derive(MergedObject, Default)]
struct AgentThreadsToBotsMutation(
    agent_threads::managed::provider_login::Mutation,
    agent_threads::managed::graphql::Mutation,
    agent_threads::provisioning::graphql::Mutation,
    os_updates::graphql::Mutation,
    access::graphql::Mutation,
    agent_threads::graphql::RemoteMutation,
    agent_threads::terms::graphql::Mutation,
    agent_threads::graphql::MarkMutation,
    agent_threads::graphql::SessionStartMutation,
    agent_threads::sessions::graphql::Mutation,
    bots::graphql::Mutation,
    bots::graphql::accounts::Mutation,
    bots::graphql::sign_ins::Mutation,
    bots::graphql::hub_sign_in::Mutation,
    bots::graphql::by_hand::Mutation,
    bots::graphql::sign_in_copy::Mutation,
);

#[derive(MergedObject, Default)]
struct BuildsToComputeMutation(
    builds::graphql::Mutation,
    builds::graphql::BuilderMutation,
    catalogue::graphql::Mutation,
    checks::graphql::Mutation,
    cloud_servers::graphql::Mutation,
    cloud_servers::graphql::ImportMutation,
    cloud_servers::graphql::SeveralMutation,
    CloudServerRemoval,
    compute::graphql::Mutation,
    compute::model_key::graphql::Mutation,
    compute::model_address::operator::Mutation,
    compute::library::graphql::Mutation,
    compute::model_search::graphql::Mutation,
    compute::copies::graphql::Mutation,
    compute::copies::graphql::ValidationMutation,
);

#[derive(MergedObject, Default)]
struct ContainersToLinksMutation(
    containers::graphql::Mutation,
    containers::graphql::SkipsMutation,
    credentials::graphql::Mutation,
    domains::graphql::Mutation,
    domains::graphql::ingress::Mutation,
    domains::dns::graphql::Mutation,
    model_gateway::graphql::Mutation,
    devices::graphql::Mutation,
    devices::graphql::screen_sharing::ScreenSharingMutation,
    devices::graphql::keep_awake::KeepAwakeMutation,
    DeviceRemoval,
    extensions::graphql::Mutation,
    link::graphql::Mutation,
    link::graphql::HostedMutation,
    link::graphql::ComputerMutation,
    links::graphql::Mutation,
);

#[derive(MergedObject, Default)]
struct MaintenanceToSessionsMutation(
    hosting::graphql::Mutation,
    hosting::catalogue_overrides::Mutation,
    hosting::graphql::RouteRequestMutation,
    hosting::graphql::RouteRemovalMutation,
    hosting::graphql::route_check::Mutation,
    maintenance::graphql::Mutation,
    metrics::graphql::device_keys::DaemonCredentialMutation,
    super::threshold_fixture::DeviceThresholdMutations,
    TokenRevocation,
    notifications::graphql::Mutation,
    places::graphql::Mutation,
    projects::graphql::Mutation,
    workstreams::graphql::Mutation,
    workstreams::graphql::StopMutation,
    jobs::graphql::Mutation,
    routes::graphql::Mutation,
    retention::graphql::Mutation,
    sessions::graphql::Mutation,
    sessions::FilesMutation,
    sessions::WakeMutation,
);

#[derive(MergedObject, Default)]
struct SourcesToSealedRecordsMutation(
    crate::life::belongings::library::graphql::Mutation,
    sources::graphql::Mutation,
    sources::graphql::GithubConnectMutation,
    trust::graphql::Mutation,
    vpn::graphql::Mutation,
    vpn::graphql::RouteMutation,
    web_interfaces::graphql::Mutation,
    files::graphql::Mutation,
    files::graphql::ProposalMutation,
    locations::graphql::Mutation,
    reminders::graphql::Mutation,
    rollout::graphql::Mutation,
    sealed_records::graphql::Mutation,
);
