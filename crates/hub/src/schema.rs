//! GraphQL schema root: merges each domain's `Query`, `Mutation` and `Subscription` (CQ-033, K3).

mod device_removal;

use std::{sync::Arc, time::Duration};

use async_graphql::{MergedObject, MergedSubscription, Schema, SchemaBuilder};
use axum::Router;
use sqlx::PgPool;

pub use device_removal::DeviceRemoval;

use crate::{
    clock::Clock,
    config::Config,
    engine::{
        extensions, files, links, locations, places, reminders, sealed_records, sources, timeline,
    },
    fleet::{
        access, agent_threads, agent_usage, builds, checks, compute,
        credentials::{self, Vault},
        devices,
        events::{
            self, Bus,
            process_log::{InternalErrors, RequestSpan},
        },
        link, maintenance, metrics, notifications, os_updates, retention,
        sessions::{self, Live},
        targets::AddressPolicy,
        trust, vpn, web_interfaces,
    },
    work::{catalogue, containers, jobs, projects, routes},
};

#[derive(MergedObject, Default)]
pub struct Query(
    os_updates::graphql::Query,
    access::graphql::Query,
    agent_threads::graphql::Query,
    agent_threads::managed::graphql::Query,
    agent_threads::provisioning::graphql::Query,
    agent_threads::graphql::RemoteQuery,
    agent_threads::sessions::graphql::Query,
    agent_usage::graphql::Query,
    agent_usage::graphql::SessionsQuery,
    builds::graphql::Query,
    catalogue::graphql::Query,
    compute::library::graphql::Query,
    compute::model_search::graphql::Query,
    compute::copies::graphql::Query,
    compute::copies::graphql::ValidationQuery,
    checks::graphql::Query,
    compute::graphql::Query,
    compute::model_key::graphql::Query,
    compute::model_address::operator::Query,
    containers::graphql::Query,
    credentials::graphql::Query,
    devices::graphql::Query,
    events::graphql::Query,
    extensions::graphql::Query,
    link::graphql::Query,
    link::graphql::RelayQuery,
    links::graphql::Query,
    maintenance::graphql::Query,
    metrics::graphql::Query,
    notifications::graphql::Query,
    places::graphql::Query,
    projects::graphql::Query,
    jobs::graphql::Query,
    routes::graphql::Query,
    retention::graphql::Query,
    sessions::graphql::Query,
    sources::graphql::Query,
    sources::graphql::GithubConnectQuery,
    timeline::graphql::Query,
    vpn::graphql::Query,
    files::graphql::Query,
    files::graphql::ProposalQuery,
    locations::graphql::Query,
    reminders::graphql::Query,
    sealed_records::graphql::Query,
);

#[derive(MergedObject, Default)]
pub struct Mutation(
    agent_threads::managed::provider_login::Mutation,
    agent_threads::managed::graphql::Mutation,
    agent_threads::provisioning::graphql::Mutation,
    os_updates::graphql::Mutation,
    access::graphql::Mutation,
    agent_threads::graphql::RemoteMutation,
    builds::graphql::Mutation,
    builds::graphql::BuilderMutation,
    catalogue::graphql::Mutation,
    checks::graphql::Mutation,
    compute::graphql::Mutation,
    compute::model_key::graphql::Mutation,
    compute::model_address::operator::Mutation,
    compute::library::graphql::Mutation,
    compute::model_search::graphql::Mutation,
    compute::copies::graphql::Mutation,
    compute::copies::graphql::ValidationMutation,
    containers::graphql::Mutation,
    credentials::graphql::Mutation,
    devices::graphql::Mutation,
    devices::graphql::screen_sharing::ScreenSharingMutation,
    DeviceRemoval,
    extensions::graphql::Mutation,
    link::graphql::Mutation,
    link::graphql::HostedMutation,
    link::graphql::ComputerMutation,
    links::graphql::Mutation,
    maintenance::graphql::Mutation,
    metrics::graphql::Mutation,
    notifications::graphql::Mutation,
    places::graphql::Mutation,
    projects::graphql::Mutation,
    jobs::graphql::Mutation,
    routes::graphql::Mutation,
    retention::graphql::Mutation,
    sessions::graphql::Mutation,
    sessions::FilesMutation,
    sessions::WakeMutation,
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
    sealed_records::graphql::Mutation,
);

#[derive(MergedSubscription, Default)]
pub struct Subscription(
    agent_threads::managed::provider_login::Subscription,
    agent_threads::graphql::Subscription,
    builds::graphql::Subscription,
    checks::graphql::Subscription,
    events::graphql::Subscription,
    metrics::graphql::Subscription,
    reminders::graphql::Subscription,
    sessions::graphql::Subscription,
    sources::graphql::Subscription,
    sources::graphql::GithubConnectSubscription,
    vpn::graphql::Subscription,
);

pub type HubSchema = Schema<Query, Mutation, Subscription>;

/// What `main.rs` builds once and the schema hands to resolvers as context data (R-002).
pub struct Dependencies {
    pub config: Arc<Config>,
    pub clock: Arc<dyn Clock>,
    pub pool: PgPool,
    pub bus: Bus,
    /// Registered as `Vault` itself, as K3 writes `.data(vault)`; a router that needs it too
    /// gets its own clone.
    pub vault: Vault,
    /// The hub's one `Live`: the tunnel router gets a clone of this same value, or no ticket
    /// the schema issues can be redeemed (R-032).
    pub live: Live,
    /// The deny list every SSH link the schema opens checks (`wakeDevice`; P2-004).
    pub policy: AddressPolicy,
    /// The hub's one `Feed`: the collector publishes on it and `metricsAdded` reads it, so
    /// `main.rs` gives the collector a clone of this same value.
    pub metrics_feed: metrics::Feed,
    /// The hub's one build `Updates`: the lease upkeep publishes on it and `buildJobUpdated`
    /// reads it, so `main.rs` gives the upkeep this same value.
    pub build_updates: builds::Updates,
    /// The release bucket `buildUploadUrls` signs for; `None` when publishing is off (BLD-060,
    /// R-108). `main.rs` gives the publish upkeep the same value.
    pub bucket: Option<Arc<builds::Bucket>>,
    /// The hub's one VPN `Feed`: the reader publishes on it and `vpn` and `vpnChanged` read
    /// it, so the upkeep gives the reader this same value.
    pub vpn_feed: vpn::Feed,
    /// The hub's one VPN broker; the reader and the VPN mutations share its turn (BD-15).
    /// `None` when `ANIMA_VPN_BROKER` is unset.
    pub vpn_broker: Option<vpn::Broker>,
    /// The sources' one registry, transport, token store and feed: the scheduler gets a clone
    /// of this same value, so `sourceAccountChanged` sees its runs (K-E1).
    pub sources: sources::Reach,
    /// The file store and its data keys (K-E4 Section 9): the `/files/v1` routes get a clone of
    /// this same value. [`files::Store::off`] when `ANIMA_FILES_DIR` is not set.
    pub files: files::Store,
    /// The hub's one way to the open applications (K-E6 Section 5): the sender of the reminders
    /// gets a clone of this same value, so it counts the open `reminderFirings`.
    pub reminders: reminders::Live,
    /// The hub's one book of session reads (THR-288, K8 Section 13.2): the daemon routes get a
    /// clone of this same value, or no read the schema asks reaches its node.
    pub session_reads: agent_threads::sessions::Reads,
}

/// Put each dependency into the schema data, with the devices loaders (WP-06 H-2);
/// resolvers read them with `ctx.data::<T>()`. The HTTP edge adds the `Operator` and the
/// `ClientAddr` to each request (D-6).
/// The access extension refuses every operation without a token except `login` (API-003).
/// Validation errors never suggest field names, and signed out they become one
/// `UNAUTHENTICATED`, so a signed-out client learns nothing about the schema (API-003,
/// API-007).
#[must_use]
pub fn build_schema(dependencies: Dependencies) -> HubSchema {
    let Dependencies {
        config,
        clock,
        pool,
        bus,
        vault,
        live,
        policy,
        metrics_feed,
        build_updates,
        bucket,
        vpn_feed,
        vpn_broker,
        sources,
        files,
        reminders,
        session_reads,
    } = dependencies;
    let builder = harden(
        Schema::build(
            Query::default(),
            Mutation::default(),
            Subscription::default(),
        ),
        production_build(),
    )
    .disable_suggestions()
    .extension(access::SignInRequired)
    .extension(projects::RequestReads)
    .data(config)
    .data(clock.clone())
    .data(pool.clone())
    .data(bus)
    .data(vault)
    .data(link::Claims::default())
    .data(link::ComputerClaims::default())
    .data(link::CommandLineClaims::default())
    .data(access::BrowserTickets::default());
    let builder = with_agent_threads(builder, session_reads);
    let builder = with_devices_loaders(builder, &pool, &clock)
        .data(checks::graphql::check_status_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(checks::graphql::last_heartbeat_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(checks::graphql::heartbeats_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(checks::graphql::check_uptime_loader(pool.clone(), clock).delay(BATCH_WINDOW))
        .data(checks::graphql::check_notifications_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(notifications::graphql::last_delivery_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(trust::graphql::host_key_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(trust::graphql::server_certificate_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(live.sightings().clone())
        .data(live)
        .data(policy)
        .data(metrics_feed)
        .data(build_updates)
        .data(bucket)
        .data(vpn_feed)
        .data(vpn_broker)
        .data(sources)
        .data(projects::KeyChanges::default());
    with_shared_records(builder, files, reminders).finish()
}

/// The engine's routes beside `/graphql`, logged by their templates only, so that an owner,
/// a name or an ingest token never reaches the log (LOG-007): the bytes of the files
/// (`/files/v1`, K-E4 Section 9), which have no 1 MiB limit because an upload stops at 256 MB
/// while it streams (FIL-005), and the way in of the OwnTracks app (`/locations/v1/owntracks`,
/// K-E4 Section 11).
pub fn engine_routes(parts: &Dependencies) -> Router {
    let (pool, bus, clock) = (&parts.pool, &parts.bus, &parts.clock);
    let files = files::router(pool, bus, clock, &parts.files);
    crate::logged(files.merge(locations::router(pool, clock, parts.files.sealing_keys())))
}

type Builder = SchemaBuilder<Query, Mutation, Subscription>;

/// The state the agent threads keep in memory: the provider sign-in replies, the pace of the
/// thread mutations and the book of session reads that the daemon routes share (THR-288).
fn with_agent_threads(builder: Builder, session_reads: agent_threads::sessions::Reads) -> Builder {
    builder
        .data(agent_threads::managed::provider_login::Replies::default())
        .data(agent_threads::MutationPace::default())
        .data(session_reads)
}

/// The state of the shared records of the engine (K-E3, K-E4, K-E6).
fn with_shared_records(
    builder: Builder,
    files: files::Store,
    reminders: reminders::Live,
) -> Builder {
    builder
        .data(timeline::Adapters::new(vec![timeline::event_log()]))
        .data(locations::Seal::new(files.sealing_keys().clone()))
        .data(files)
        .data(links::TitleSources::new(vec![places::record_titles()]))
        .data(places::Holders::default())
        .data(reminders)
}

/// The devices loaders (R-014), with the devices fields that join checks and metrics
/// (API-005).
fn with_devices_loaders(builder: Builder, pool: &PgPool, clock: &Arc<dyn Clock>) -> Builder {
    builder
        .data(devices::graphql::site_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::devices_by_site_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::credential_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::rdp_credential_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::vnc_credential_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(
            devices::graphql::screen_sharing::vnc_credential_source_loader(pool.clone())
                .delay(BATCH_WINDOW),
        )
        .data(
            devices::graphql::screen_sharing::screen_sharing_setup_loader(pool.clone())
                .delay(BATCH_WINDOW),
        )
        .data(devices::graphql::device_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::web_interfaces_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::web_interface_suggestions_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::status_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::uptime_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::checks_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::resolved_ip_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::readings_loader(pool.clone(), clock.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::gpus_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::batteries_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::stale_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::daemon_version_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(devices::graphql::daemon_need_loader(pool.clone()).delay(BATCH_WINDOW))
        .data(
            devices::graphql::work_loader(Arc::new(jobs::MachineWork::new(
                pool.clone(),
                clock.clone(),
            )))
            .delay(BATCH_WINDOW),
        )
}

/// API-007: release builds are production builds; debug builds keep introspection for tooling.
const fn production_build() -> bool {
    !cfg!(debug_assertions)
}

#[cfg(test)]
mod tests;

/// API-005: how long every loader waits to gather keys. A device page nests several loaders,
/// and the 1 ms default splits their batches once a page holds a few hundred rows (342
/// statements for 163 devices in a debug build, against 15 for 13); each split repeats the
/// reads of a batch. 10 ms costs that much latency per nesting level.
const BATCH_WINDOW: Duration = Duration::from_millis(10);

/// API-004: deepest query accepted.
const MAX_DEPTH: usize = 10;
/// API-004: most fields one query may select (each field costs 1). The operator's own client is
/// the only caller. Assuming its largest screen selects under 100 fields, 500 leaves room for
/// growth and still stops a query that fans out to thousands of fields. Revisit if a real
/// query comes near it.
const MAX_COMPLEXITY: usize = 500;

/// Applies the query limits (API-004), the process-log extensions (LOG-002, API-010) and, when
/// `production` is set, turns introspection off (API-007; there is no playground route).
#[must_use]
pub fn harden<Q, M, S>(
    builder: SchemaBuilder<Q, M, S>,
    production: bool,
) -> SchemaBuilder<Q, M, S> {
    let builder = builder
        .limit_depth(MAX_DEPTH)
        .limit_complexity(MAX_COMPLEXITY)
        .extension(RequestSpan)
        .extension(InternalErrors);
    if production {
        builder.disable_introspection()
    } else {
        builder
    }
}
