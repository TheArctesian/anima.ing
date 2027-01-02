//! GraphQL schema root: merges each domain's `Query`, `Mutation` and `Subscription` (CQ-033, K3);
//! `roots` groups the `Query` and the `Mutation`.

mod cloud_server_ends;
mod cloud_server_removal;
mod device_removal;
mod loaders;
pub(crate) mod managed_files;
pub mod primed;
mod roots;
mod session_paths;
#[cfg(test)]
mod staging;
mod threshold_fixture;
mod token_revocation;

use std::{sync::Arc, time::Duration};

use async_graphql::{MergedSubscription, Schema, SchemaBuilder};
use axum::Router;
use sqlx::PgPool;

pub use cloud_server_ends::CloudServerEnds;
pub use cloud_server_removal::CloudServerRemoval;
pub use device_removal::DeviceRemoval;
pub use roots::{Mutation, Query};
#[cfg(any(test, feature = "test-support"))]
pub use threshold_fixture::{FixtureThresholdError, evaluate_threshold_fixture};
pub use token_revocation::TokenRevocation;

use loaders::{with_devices_loaders, with_field_loaders};

use crate::{
    clock::Clock,
    config::Config,
    engine::{files, links, locations, places, reminders, sources, timeline},
    fleet::{
        access, agent_threads, bots, builds, checks, cloud_servers,
        credentials::Vault,
        events::{
            self, Bus,
            process_log::{InternalErrors, RequestSpan},
        },
        link, metrics, model_gateway,
        sessions::{self, Live},
        targets::AddressPolicy,
        vpn,
    },
    work::{domains, projects, workstreams},
};

#[derive(MergedSubscription, Default)]
pub struct Subscription(
    agent_threads::managed::provider_login::Subscription,
    agent_threads::graphql::Subscription,
    bots::graphql::hub_sign_in::Subscription,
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
    /// The facts of the nodes for the gate of `runBot` (TH193); `main.rs` reads them from the
    /// domains that hold them, as the schedule does.
    pub bot_nodes: Arc<dyn bots::schedule::Nodes>,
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
    /// The hub's one handle of its runner (K12, TH215): `hubRunner` and the warning of a small
    /// hub (`Bot.hubLoadWarning`, K12 Section 9) read it, and `main.rs` gives the socket of the
    /// channel this same value.
    pub runner: bots::runner::channel::Link,
    /// The hub's one book of session reads (THR-288, K8 Section 13.2): the daemon routes get a
    /// clone of this same value, or no read the schema asks reaches its node.
    pub session_reads: agent_threads::sessions::Reads,
    /// The hub's one `Arrivals` of thread entries: the daemon routes and the runs of the bots get
    /// a clone of this same value, so `agentThreadEntries` hears of each entry at its commit (THR-023).
    pub thread_arrivals: agent_threads::Arrivals,
    /// The hub's one book of requests for the copy of a sign-in (K8 Sections 14.3 to 14.5): the
    /// daemon routes get a clone of this same value, and `main.rs` closes it when the hub stops.
    pub sign_in_copies: bots::sign_ins::requests::CopyRequests,
    /// The turns of the daemon file route (K8 Section 8.3): the daemon routes and the rollouts
    /// get a clone of this same value, so a rollout sees which machines get a file now.
    pub file_turns: crate::fleet::rollout::release::FileTurns,
    /// The way out to the cloud providers of the person (CVM-030); a test answers in its place.
    pub cloud_caller: Arc<dyn cloud_servers::providers::Caller>,
    /// The way to a provider of cloud models, whose answers come in parts (MGW-006).
    pub model_provider: Arc<dyn model_gateway::provider::Provider>,
    /// The hub's one book of install claims: the requests and the loop that follows new cloud
    /// servers get a clone of this same value.
    pub computer_claims: link::ComputerClaims,
    /// What the pieces of a workstream ask of GitHub (WKS-006); a test answers in its place.
    pub workstream_forge: Arc<dyn workstreams::facts::Forge>,
}

/// Where a hub that names no other release host reads the newest release (ROL-006).
const RELEASE_HOST: &str = "https://releases.anima.ing";

impl Dependencies {
    /// What the cloud servers work with: the same for the requests and for their loop.
    #[must_use]
    pub fn cloud_servers(&self) -> cloud_servers::CloudServers {
        let releases = self.config.release_host.as_deref();
        cloud_servers::CloudServers {
            db: self.pool.clone(),
            bus: self.bus.clone(),
            clock: self.clock.clone(),
            vault: self.vault.clone(),
            caller: self.cloud_caller.clone(),
            releases: releases.unwrap_or(RELEASE_HOST).to_owned(),
            link_control: self.config.link_control.clone(),
            claims: self.computer_claims.clone(),
        }
    }

    /// The model providers of the person (MGW-018).
    fn model_gateway(&self) -> model_gateway::ModelGateway {
        model_gateway::ModelGateway {
            db: self.pool.clone(),
            bus: self.bus.clone(),
            clock: self.clock.clone(),
            vault: self.vault.clone(),
            caller: self.cloud_caller.clone(),
        }
    }

    /// The DNS accounts of the person (HOST-076).
    fn dns_accounts(&self) -> domains::dns::DnsAccounts {
        domains::dns::DnsAccounts::new(
            (self.pool.clone(), self.bus.clone()),
            self.clock.clone(),
            self.vault.clone(),
            self.cloud_caller.clone(),
        )
    }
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
    schema_builder(dependencies).finish()
}

/// Install a disposable DNS observation at the H111 boundary.
#[cfg(feature = "test-support")]
#[must_use]
pub fn build_schema_with_route_check_dns(
    dependencies: Dependencies,
    dns: crate::work::hosting::graphql::route_check::TestDns,
) -> HubSchema {
    schema_builder(dependencies).data(dns).finish()
}

/// The roots with the limits and the sign-in check of each request.
fn guarded_roots() -> Builder {
    harden(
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
    .extension(primed::Primed)
}

fn schema_builder(dependencies: Dependencies) -> Builder {
    let builder = with_providers(guarded_roots(), &dependencies);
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
        runner,
        session_reads,
        thread_arrivals,
        bot_nodes,
        sign_in_copies,
        file_turns: _,
        cloud_caller: _,
        model_provider: _,
        computer_claims,
        workstream_forge,
    } = dependencies;
    let paths = session_paths::of(&config, &vpn_feed);
    let builder = builder
        .data(config)
        .data(clock.clone())
        .data(pool.clone())
        .data(bus)
        .data(std::sync::Arc::new(vault.clone())
            as std::sync::Arc<
                dyn crate::fleet::agent_threads::managed::PartCipher,
            >)
        .data(vault);
    let builder = with_bots(builder, runner, bot_nodes, sign_in_copies);
    let builder = with_pending_requests(builder, session_reads, thread_arrivals);
    let builder = with_devices_loaders(builder, &pool, &clock);
    let builder = with_field_loaders(builder, &pool, &clock)
        .data(live.sightings().clone())
        .data(live)
        .data(policy)
        .data(metrics_feed)
        .data(build_updates)
        .data(bucket)
        .data(vpn_feed)
        .data(paths)
        .data(vpn_broker)
        .data(sources)
        .data(projects::KeyChanges::default())
        .data(computer_claims)
        .data(workstream_forge);
    with_shared_records(builder, files, reminders)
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

/// The accounts of the person at providers on the internet.
fn with_providers(builder: Builder, parts: &Dependencies) -> Builder {
    builder
        .data(parts.cloud_servers())
        .data(parts.dns_accounts())
        .data(parts.model_gateway())
}

/// The parts that the bots of Code read: the runner of the hub, the facts of the nodes and the
/// open requests for a copy of a sign-in.
fn with_bots(
    builder: Builder,
    runner: bots::runner::channel::Link,
    nodes: Arc<dyn bots::schedule::Nodes>,
    copies: bots::sign_ins::requests::CopyRequests,
) -> Builder {
    bots::runner::with_link(builder.data(nodes).data(copies), runner)
}

/// The state that the hub starts empty and keeps in memory only: the open sign-in replies,
/// claims and browser tickets, the pace of the remote thread changes, the session reads and the
/// wake-ups of the followed threads.
fn with_pending_requests(
    builder: Builder,
    reads: agent_threads::sessions::Reads,
    arrivals: agent_threads::Arrivals,
) -> Builder {
    builder
        .data(reads)
        .data(arrivals)
        .data(bots::sign_ins::workspace::sender())
        .data(bots::graphql::hub_sign_in::Replies::default())
        .data(agent_threads::managed::provider_login::Replies::default())
        .data(link::Claims::default())
        .data(link::CommandLineClaims::default())
        .data(access::BrowserTickets::default())
        .data(agent_threads::MutationPace::default())
}

/// The state of the shared records of the engine (K-E3, K-E4, K-E6).
fn with_shared_records(
    builder: Builder,
    files: files::Store,
    reminders: reminders::Live,
) -> Builder {
    builder
        .data(timeline::Adapters::new(vec![
            timeline::event_log(),
            Arc::new(crate::life::belongings::library::Reading),
        ]))
        .data(locations::Seal::new(files.sealing_keys().clone()))
        .data(files)
        .data(links::TitleSources::new(vec![places::record_titles()]))
        .data(places::Holders::new(vec![Arc::new(
            crate::life::belongings::library::Reading,
        )]))
        .data(reminders)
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
        .data(threshold_fixture::issuer())
        .data(threshold_fixture::ProjectionBudget::new())
        .data(threshold_fixture::ReviewTime::new())
        .extension(threshold_fixture::Limits)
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
