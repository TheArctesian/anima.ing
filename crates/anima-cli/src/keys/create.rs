//! `anima key create`: the one place an API key's secret is shown (INT-003).

use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::documents::{KeyCreate, key_create};
use super::expiry;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::one_time_secret::{Secret, ToFile, Works, show_once};
use crate::output::text::enum_name;

#[derive(Debug, clap::Args)]
pub struct CreateArgs {
    /// A name for the key, 1 to 64 characters and unique.
    #[arg(long)]
    name: String,
    /// What the key may do: read, or read and change.
    #[arg(long, value_enum, default_value_t = ScopeArg::Read)]
    scope: ScopeArg,
    /// Who uses the key: a script you run (user) or an AI agent (agent). The hub records each
    /// change made with an agent key as the work of an AI agent. It cannot change later.
    #[arg(long = "for", value_enum)]
    made_for: MadeForArg,
    /// Optional write-key permission. Repeat for more than one. A login or browser
    /// session can grant device-lease, Hosting and application-history permissions.
    #[arg(long = "permission", value_enum)]
    permissions: Vec<PermissionArg>,
    /// One application UUID, machine UUID and expiry, joined by slashes. Repeat up to eight times.
    #[arg(long, value_name = "APP/DEVICE/RFC3339", value_parser = history_scope)]
    history_scope: Vec<HistoryScope>,
    /// Grant one exact configuration tuple with a Login or Browser credential. Repeat up to eight times.
    #[arg(long, value_name = "APP/DEVICE/RFC3339", value_parser = history_scope)]
    configuration_scope: Vec<HistoryScope>,
    /// When the key stops working: a number of days (90d) or a time (2027-01-31T00:00:00Z),
    /// at most a year from now.
    #[arg(long)]
    expires: String,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum ScopeArg {
    Read,
    Write,
}

/// K1 `KeyPermission` (R-335).
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum PermissionArg {
    DevicePolicy,
    DeviceLease,
    HostingRequest,
    HostingRouteRequest,
    HostingDomainRequest,
    HostingRouteRemovalRequest,
    ApplicationHistory,
    CatalogueOverrideRequest,
    ApplicationConfiguration,
    /// It costs money: the key can create and delete servers in your cloud accounts.
    CloudServers,
    /// Read your domains and DNS records and prepare changes. It cannot approve one.
    Dns,
}

#[derive(Clone, Debug)]
struct HistoryScope {
    application_id: Uuid,
    device_id: Uuid,
    expires_at: DateTime<Utc>,
}

fn history_scope(value: &str) -> Result<HistoryScope, &'static str> {
    let mut fields = value.split('/');
    let (Some(application), Some(device), Some(expiry), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err(
            "enter an application UUID, machine UUID and RFC3339 expiry separated by slashes",
        );
    };
    Ok(HistoryScope {
        application_id: application
            .parse()
            .map_err(|_| "enter an application UUID")?,
        device_id: device.parse().map_err(|_| "enter a machine UUID")?,
        expires_at: DateTime::parse_from_rfc3339(expiry)
            .map_err(|_| "enter an RFC3339 expiry")?
            .to_utc(),
    })
}

/// K1 `MadeFor` (LOG-015).
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum MadeForArg {
    User,
    Agent,
}

impl CreateArgs {
    /// Shows the secret alone on standard output, with the key and the note that the secret is
    /// shown one time on standard error. With `--json`, the K1 `ApiKeyCreated`.
    ///
    /// # Errors
    /// [`Failure::Usage`] for an unusable `--expires`; the hub's refusal (`VALIDATION`,
    /// `CONFLICT` for a name in use, `FORBIDDEN` for an API key).
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let expires_at =
            expiry::parse(&self.expires, Utc::now()).map_err(|error| Failure::Usage {
                message: error.to_string(),
                hint: None,
            })?;
        let hub = invocation.hub()?;
        let input = self.input(expires_at);
        let created = hub
            .run::<KeyCreate>(key_create::Variables { input })
            .await?
            .create_api_key;
        let key = &created.key;
        invocation.output.note(&format!(
            "API key {} ({}, for {}{}), id {}, expires {}. The hub keeps only its hash.",
            key.name,
            enum_name(&key.scope),
            enum_name(&key.made_for),
            permissions_note(&key.permissions),
            key.id,
            key.expires_at
        ));
        let public = json!({
            "key": {
                "id": key.id, "name": key.name, "scope": enum_name(&key.scope),
                "madeFor": enum_name(&key.made_for),
                "permissions": key.permissions.iter().map(enum_name).collect::<Vec<_>>(),
                "prefix": key.prefix, "expiresAt": key.expires_at,
                "createdAt": key.created_at, "lastUsedAt": key.last_used_at,
            },
        });
        let secret = Secret {
            label: "API key secret",
            field: "secret",
            value: &created.secret,
            to_file: &ToFile::default(),
            works: Works::Once,
        };
        show_once(invocation, &secret, public)
    }

    fn input(self, expires_at: String) -> key_create::ApiKeyInput {
        key_create::ApiKeyInput {
            name: self.name,
            scope: self.scope.k1(),
            made_for: self.made_for.k1(),
            permissions: self.permissions.iter().map(|p| p.k1()).collect(),
            application_history: (!self.history_scope.is_empty()).then(|| {
                self.history_scope
                    .into_iter()
                    .map(|scope| key_create::ApplicationHistoryScopeInput {
                        application_id: scope.application_id.to_string(),
                        device_id: scope.device_id.to_string(),
                        expires_at: scope.expires_at.to_rfc3339(),
                    })
                    .collect()
            }),
            application_configuration: (!self.configuration_scope.is_empty()).then(|| {
                self.configuration_scope
                    .into_iter()
                    .map(|scope| key_create::ApplicationConfigurationScopeInput {
                        application_id: scope.application_id.to_string(),
                        device_id: scope.device_id.to_string(),
                        expires_at: scope.expires_at.to_rfc3339(),
                    })
                    .collect()
            }),
            device_threshold_scope: None,
            expires_at,
        }
    }
}

/// ", with `DEVICE_POLICY`" for a key that holds a permission; nothing for a key that holds none.
fn permissions_note(held: &[key_create::KeyPermission]) -> String {
    if held.is_empty() {
        return String::new();
    }
    let names: Vec<String> = held.iter().map(enum_name).collect();
    format!(", with {}", names.join(", "))
}

impl PermissionArg {
    const fn k1(self) -> key_create::KeyPermission {
        match self {
            Self::DevicePolicy => key_create::KeyPermission::DEVICE_POLICY,
            Self::DeviceLease => key_create::KeyPermission::DEVICE_LEASE,
            Self::HostingRequest => key_create::KeyPermission::HOSTING_REQUEST,
            Self::HostingRouteRequest => key_create::KeyPermission::HOSTING_ROUTE_REQUEST,
            Self::HostingDomainRequest => key_create::KeyPermission::HOSTING_DOMAIN_REQUEST,
            Self::HostingRouteRemovalRequest => {
                key_create::KeyPermission::HOSTING_ROUTE_REMOVAL_REQUEST
            }
            Self::ApplicationHistory => key_create::KeyPermission::APPLICATION_HISTORY,
            Self::CatalogueOverrideRequest => key_create::KeyPermission::CATALOGUE_OVERRIDE_REQUEST,
            Self::ApplicationConfiguration => key_create::KeyPermission::APPLICATION_CONFIGURATION,
            Self::CloudServers => key_create::KeyPermission::CLOUD_SERVERS,
            Self::Dns => key_create::KeyPermission::DNS,
        }
    }
}

impl MadeForArg {
    const fn k1(self) -> key_create::MadeFor {
        match self {
            Self::User => key_create::MadeFor::USER,
            Self::Agent => key_create::MadeFor::AGENT,
        }
    }
}

impl ScopeArg {
    const fn k1(self) -> key_create::TokenScope {
        match self {
            Self::Read => key_create::TokenScope::READ,
            Self::Write => key_create::TokenScope::WRITE,
        }
    }
}
