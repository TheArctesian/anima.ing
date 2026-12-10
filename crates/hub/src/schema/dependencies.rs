//! What `main.rs` builds once for the schema and the routes (R-002).

use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    clock::Clock,
    config::Config,
    engine::{files, reminders, sources},
    fleet::{
        agent_threads, bots, builds, credentials::Vault, events::Bus, metrics, sessions::Live,
        targets::AddressPolicy, vpn,
    },
};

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
    /// The hub's one book of requests for the copy of a sign-in (K8 Sections 14.3 to 14.5): the
    /// daemon routes get a clone of this same value, and `main.rs` closes it when the hub stops.
    pub sign_in_copies: bots::sign_ins::requests::CopyRequests,
}
