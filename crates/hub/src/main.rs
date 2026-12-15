//! Hub binary: serves the router or runs one of its commands (R-016, D-9, FRN-003, FRN-004, R-179).

mod core_dumps;
#[path = "main/history.rs"]
mod history;
#[path = "main/storage.rs"]
mod startup_storage;
#[cfg(unix)]
use startup_storage::artifact_store;
use startup_storage::{file_store, release_bucket, vault};
mod shutdown;
use shutdown::first_stop_signal;
mod operator;
mod upkeep;

use std::{collections::BTreeMap, process::ExitCode, sync::Arc};

use anima_hub::{
    DRAIN_LIMIT, Shutdown,
    clock::SystemClock,
    config::{self, Config},
    engine::{files, locations, reminders},
    fleet::{
        access::{self, listen},
        bots::{runner::channel::Link, sign_ins::requests::CopyRequests},
        builds,
        events::{self, Bus, process_log},
        metrics, sessions,
        targets::AddressPolicy,
        vpn,
    },
    schema::Dependencies,
    serve_until,
    work::projects,
};
use anima_runner_channel::admission::Need;
use sqlx::PgPool;

/// Signals buffered for each live subscriber (LOG-010).
const BUS_CAPACITY: usize = 1024;

#[derive(Debug, thiserror::Error)]
enum StartError {
    #[error("invalid configuration")]
    Config(#[from] config::Error),
    #[cfg(unix)]
    #[error("private artifact storage could not be opened: {0}")]
    Artifacts(#[from] anima_hub::work::artifacts::Error),
    #[error("{0}")]
    Sources(#[from] anima_hub::engine::sources::BuildFailed),
    #[error("the database URL file cannot be read ({0})")]
    DatabaseUrl(std::io::ErrorKind),
    #[error("the database is unavailable")]
    Database(#[from] sqlx::Error),
    #[error(
        "rollback history upgrade held. Follow ROL-036 in docs/procedures/releases.md before running migrate --review-history"
    )]
    HistoryHold,
    #[error("the database migrations failed")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error("invalid log setup")]
    Log(#[from] process_log::Error),
    /// Names the path only; the source error never holds key bytes (SEC-004).
    #[error("cannot load the credential key from {path}: {source}")]
    Key {
        path: String,
        source: anima_hub::fleet::credentials::Error,
    },
    #[error("{0}")]
    RuntimeRole(#[from] events::RoleError),
    /// The events error's text is fixed and holds no value (LOG-007).
    #[error("the audit entries cannot be linked in the hash chain ({0})")]
    AuditChain(#[from] events::Error),
    /// The builds error's text is fixed and holds no value (LOG-007).
    #[error("the builders that went with the operator's tokens cannot be audited ({0})")]
    Builds(#[from] builds::Error),
    /// The source's text is fixed and holds no value (LOG-007).
    #[error("the sessions a previous hub left open cannot be ended ({0})")]
    StaleSessions(#[from] sessions::Error),
    #[error("hub failed to serve")]
    Serve(#[from] std::io::Error),
    /// Names the address or the certificate fault kind, never file content (SEC-001).
    #[error("{0}")]
    Listen(#[from] listen::Error),
    #[error("the hub is not healthy: {0}")]
    Health(#[from] listen::HealthError),
    #[error(
        "usage: anima-hub [migrate [--review-history | --check-history <cluster>] | operator set <username> | operator create <username> | \
         operator show | operator totp <username> [--disable | --new] | health | \
         release <sign | check | publish> <target> <version> <folder>]"
    )]
    Usage,
    /// The enrolment URI holds the secret, so it is shown only on a terminal (LOG-007).
    #[error("run operator totp on a terminal: the enrolment URI is shown only there")]
    NotATerminal,
    #[error("the password cannot be read from standard input")]
    Stdin,
    #[error("the password, the TOTP secret and the code cannot be read from standard input")]
    CreateInput,
    /// A terminal would echo the password and the secret (LOG-007).
    #[error(
        "operator create reads the password, the TOTP secret and the code from a pipe: pipe the \
         three lines in; a terminal would show them"
    )]
    CreateFromTerminal,
    #[error("{0}")]
    Operator(#[from] access::Error),
    /// The cause is in the process log, by fault word and SQLSTATE (LOG-007).
    #[error("the permitted networks cannot be stored")]
    PermittedNetworks,
    /// Names the setting, never a value (SEC-004, LOG-007).
    #[error("{0}")]
    Bucket(#[from] builds::BucketError),
    #[error("core dumps cannot be turned off: {0}")]
    CoreDumps(std::io::Error),
    /// Names a setting, a file or a check, never a value (LOG-007).
    #[error("{0}")]
    Release(#[from] builds::ReleaseError),
    #[error("the HTTP client cannot start")]
    Http,
    /// Names a key, never its bytes (VLT-003, LOG-007).
    #[error("the data keys cannot be used: {0}")]
    SealingKeys(#[from] anima_hub::engine::sealing_keys::SealingKeyError),
}

/// Prints the plain error (`Display`, never `Debug`) and exits with a failure code.
#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anima-hub: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), StartError> {
    // Before any secret is read: the vault key, the R2 token and the updater key (D-45).
    core_dumps::forbid().map_err(StartError::CoreDumps)?;
    let env = config::collect_env(std::env::vars_os())?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // Before the hub's own settings are read: the release commands need none of them.
    if let ["release", rest @ ..] = args.as_slice() {
        return release(&env, rest).await;
    }
    let config = Arc::new(config::from_env(&env)?);
    match args.as_slice() {
        [] => serve(config).await,
        ["migrate"] => history::migrate(&config, false).await,
        ["migrate", "--review-history"] => history::migrate(&config, true).await,
        ["migrate", "--check-history", cluster] => history::check(&config, cluster).await,
        ["operator", "set", username] => operator::set(&config, username).await,
        ["operator", "create", username] => operator::create(&config, username).await,
        ["operator", "show"] => operator::show(&config).await,
        ["health"] => Ok(listen::check_health(config.listen, tls_files(&config)).await?),
        // Each flag is a valid username, so a flag alone is refused rather than enrolled.
        ["operator", "totp", "--disable" | "--new"] => Err(StartError::Usage),
        ["operator", "totp", username] => operator::enrol_totp(&config, username).await,
        ["operator", "totp", username, "--disable"] => {
            operator::disable_totp(&config, username).await
        }
        ["operator", "totp", username, "--new"] => operator::new_totp(username),
        _ => Err(StartError::Usage),
    }
}

async fn release(env: &BTreeMap<String, String>, args: &[&str]) -> Result<(), StartError> {
    let http = upkeep::publishing_client().map_err(|_| StartError::Http)?;
    println!("{}", builds::release_command(env, args, &http).await?);
    Ok(())
}

/// The certificate files when both TLS variables are set (WP-04 names one `tls.pem` twice).
fn tls_files(config: &Config) -> Option<listen::TlsFiles> {
    let files = config
        .tls_cert_file
        .clone()
        .zip(config.tls_key_file.clone());
    files.map(|(cert, key)| listen::TlsFiles { cert, key })
}

/// An empty `ANIMA_PROBE_DENY` is allowed but logged at start (R-030, K7); a hosted hub never
/// gets here with one, because its configuration refuses it.
fn warn_without_probe_deny(config: &Config) {
    if config.probe_deny.is_empty() {
        tracing::warn!("ANIMA_PROBE_DENY is empty: checks may probe the hub's own networks");
    }
}

async fn database(config: &Config) -> Result<PgPool, StartError> {
    let pool = connect(config).await?;
    events::check_runtime_role(&pool).await?;
    history::require_schema(&mut *pool.acquire().await?).await?;
    link_audit_entries(&pool).await?;
    permit_networks(&pool, config).await?;
    Ok(pool)
}

/// In the link mode `anima-link` reaches the hub here (one-click plan S5); in the hosted mode the hub's own daemon reaches only the routes of K8 (HMD-071).
fn private_sockets(
    config: &Config,
) -> Result<(Option<listen::LinkSocket>, Option<listen::LinkSocket>), StartError> {
    let link = config.link_socket.as_deref();
    let own_daemon = config.own_daemon.as_ref().map(|own| own.socket.as_path());
    Ok((
        link.map(listen::link_socket).transpose()?,
        own_daemon.map(listen::own_daemon_socket).transpose()?,
    ))
}

/// One deny list for every outbound connection; `tunnels` says which path takes it how.
/// A hub with a link reaches the computers of the link through its dial socket (HMD-048).
fn address_policy(config: &Config) -> AddressPolicy {
    let link_dial = config.link_control.as_deref();
    AddressPolicy::new(config.probe_deny.clone())
        .reaching_link(link_dial.and_then(anima_hub::config::dial_socket))
}

/// The handle of the runner: `NOT_INSTALLED` without a socket (K12 Section 12). The size rule
/// takes the placeholders of K12 Section 9 until TH219 measures a run.
fn runner_link(installed: bool) -> Link {
    if installed {
        Link::new(Need::PLACEHOLDER)
    } else {
        Link::absent()
    }
}

/// The first stop signal. Each open copy of a sign-in then ends, and no new one starts, so no
/// `copyAgentSignInToHub` holds the drain (K8 Section 14.3).
async fn stop_signal(copies: CopyRequests) {
    first_stop_signal().await;
    copies.close();
}

/// The ways in of the hub: its network address behind the edge, the socket of the link and the
/// socket of its own daemon.
fn entrance(
    listening: listen::Listening,
    edge: access::Edge,
    (link, own_daemon): (Option<listen::LinkSocket>, Option<listen::LinkSocket>),
) -> listen::Entrance {
    listening
        .admitting(edge)
        .with_link(link)
        .with_own_daemon(own_daemon)
}

async fn serve(config: Arc<Config>) -> Result<(), StartError> {
    process_log::init(&config.log)?;
    let clock: Arc<dyn anima_hub::clock::Clock> = Arc::new(SystemClock);
    // Bind check and certificate first: a refused address needs no key or database (NET-003).
    let listening = listen::listen(config.listen, tls_files(&config), clock.clone()).await?;
    let sockets = private_sockets(&config)?;
    warn_without_probe_deny(&config);
    let vault = vault(&config)?;
    let files = file_store(&config, &vault)?;
    let bucket = release_bucket(&config)?;
    #[cfg(unix)]
    let artifacts = artifact_store(config.artifact_storage.clone(), clock.clone()).await?;
    let pool = database(&config).await?;
    let policy = address_policy(&config);
    let live = open_sessions(&pool, clock.now())
        .await?
        .denying(policy.clone());
    tracing::info!(listen = %listening.local_addr()?, "hub started");
    let bus = Bus::new(BUS_CAPACITY);
    // A hosted hub's own checks are ready before the scheduler runs.
    let hosted = upkeep::hosted(&config, &pool, &bus, &clock).await;
    let copies = CopyRequests::default();
    let dependencies = Dependencies {
        sources: source_reach(&files, &policy)?,
        vpn_broker: config.vpn_broker.clone().map(vpn::Broker::new),
        runner: runner_link(config.runner.is_some()),
        bot_nodes: upkeep::bot_schedule::node_facts(&pool, &clock),
        config,
        clock: clock.clone(),
        pool: pool.clone(),
        bus: bus.clone(),
        vault,
        live: live.clone(),
        policy,
        metrics_feed: metrics::Feed::new(),
        build_updates: builds::Updates::new(),
        bucket,
        vpn_feed: vpn::Feed::new(),
        files,
        reminders: reminders::Live::default(),
        session_reads: anima_hub::fleet::agent_threads::sessions::Reads::default(),
        sign_in_copies: copies.clone(),
    };
    let background = upkeep::spawn(&dependencies, hosted);
    // Every route is behind the same permitted-networks check (K3, NET-002).
    let edge = access::Edge::new(pool.clone(), bus, clock.clone());
    #[cfg(unix)]
    let app = anima_hub::all_routes_with_artifacts(dependencies, edge.clone(), artifacts);
    #[cfg(not(unix))]
    let app = anima_hub::all_routes(dependencies, edge.clone());
    let shutdown = Shutdown {
        db: pool,
        live,
        clock,
        drain_limit: DRAIN_LIMIT,
    };
    let entrance = entrance(listening, edge, sockets);
    serve_until(entrance, app, shutdown, stop_signal(copies)).await;
    background.iter().for_each(tokio::task::JoinHandle::abort);
    Ok(())
}

/// A hub fault is logged by its fault word and SQLSTATE, never with content (LOG-007); a refused network keeps its plain message.
async fn permit_networks(pool: &PgPool, config: &Config) -> Result<(), StartError> {
    let stored = access::permit_networks(pool, &config.permitted_networks).await;
    stored.map_err(|error| {
        if error.fault().is_none() {
            return StartError::Operator(error);
        }
        process_log::log_failure(&error.into_response_error());
        StartError::PermittedNetworks
    })
}

/// Logs only the number of stale rows that ended.
async fn open_sessions(
    pool: &PgPool,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<sessions::Live, StartError> {
    let (live, ended) = sessions::open(pool, now).await?;
    tracing::info!(ended, "stale sessions ended");
    Ok(live)
}

fn source_reach(
    files: &files::Store,
    policy: &AddressPolicy,
) -> Result<anima_hub::engine::sources::Reach, StartError> {
    // The sources reach only their declared API bases, through the same deny list (K-E1).
    // The Dawarich pull stores its points with the sealing keys of the positions (R-261).
    let positions = locations::Seal::new(files.sealing_keys().clone());
    let intakes = vec![projects::intake(), locations::dawarich_intake(positions)];
    anima_hub::source_reach(intakes, policy.clone()).map_err(Into::into)
}

/// Each command that writes to the audit log calls this before anything writes an audit entry (LOG-026).
async fn link_audit_entries(pool: &PgPool) -> Result<(), StartError> {
    let linked = events::link_existing(pool).await?;
    if linked > 0 {
        tracing::info!(linked, "audit entries linked in the hash chain");
    }
    Ok(())
}

/// Connects to the database named in `ANIMA_DATABASE_URL_FILE` (DB-002).
async fn connect(config: &Config) -> Result<PgPool, StartError> {
    let url = zeroize::Zeroizing::new(
        std::fs::read_to_string(&config.database_url_file)
            .map_err(|error| StartError::DatabaseUrl(error.kind()))?,
    );
    Ok(PgPool::connect(url.trim()).await?)
}
