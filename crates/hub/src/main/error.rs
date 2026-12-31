//! Startup and operator command failures. Keep diagnostic text free of secrets.
use super::{access, builds, config, events, listen, process_log, sessions};

#[derive(Debug, thiserror::Error)]
pub(super) enum StartError {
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
    /// Names the version of the ledger row, never its SQL (ROL-070, LOG-007).
    #[error("{0}: the way back to this release is the copy made before the update (ROL-036)")]
    NewerLedger(#[from] anima_hub::fleet::rollout::ledger::Refusal),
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
    /// The source's text is fixed and holds no value (LOG-007).
    #[error("the live sessions of the hub cannot be counted ({0})")]
    CountSessions(#[source] sessions::Error),
    /// The source's text is fixed and holds no value (LOG-007).
    #[error("the builds that run cannot be counted ({0})")]
    CountBuilds(#[source] builds::Error),
    /// The source's text is fixed and holds no value (LOG-007).
    #[error("the sign-ins of the agent programs cannot be made accounts ({0})")]
    AgentAccounts(#[source] anima_hub::fleet::bots::Error),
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
         release <sign | check | publish> <target> <version> <folder> | \
         update fetch <target> <folder> [<version>]]"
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
    #[error("this hub was built with no release version: name the version to fetch")]
    NoReleaseVersion,
    #[error("the public key in this program is not a minisign public key")]
    PublicKey,
    #[error("the folder of the kept releases cannot be used ({0})")]
    Folder(std::io::ErrorKind),
    /// Names a part of the release or a refusal code, never bytes of it (ROL-011, LOG-007).
    #[error("{0}")]
    Fetch(#[from] anima_hub::fleet::rollout::release::FetchError),
    /// Names a key, never its bytes (VLT-003, LOG-007).
    #[error("the data keys cannot be used: {0}")]
    SealingKeys(#[from] anima_hub::engine::sealing_keys::SealingKeyError),
}
