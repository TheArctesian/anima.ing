//! Compare one local declaration. Only the existing two-ID read crosses the Hub boundary.

use compose_rules::forms::is_name;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Failure, Hub, Output, Table, enum_name, read};

#[derive(clap::Args, Deserialize, JsonSchema)]
#[command(disable_version_flag = true)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Args {
    /// Exact managed application UUID.
    #[arg(value_name = "APPLICATION")]
    application_id: String,
    /// Exact installed machine UUID.
    #[arg(long = "device")]
    device_id: String,
    /// Exact recorded version returned by application config.
    #[arg(long)]
    version: String,
    /// One recorded Compose service.
    #[arg(long)]
    service: String,
    /// `NO`, `ALWAYS`, `UNLESS_STOPPED` or `ON_FAILURE`.
    #[arg(long)]
    restart: String,
    /// Optional unsigned decimal retry count for `ON_FAILURE`. Zero is uncapped.
    #[arg(long)]
    failure_limit: Option<String>,
}

impl std::fmt::Debug for Args {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Diff").finish_non_exhaustive()
    }
}

#[derive(Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Policy {
    mode: String,
    failure_limit: Option<String>,
}

impl Policy {
    fn proposed(
        service: &str,
        mode: String,
        failure_limit: Option<String>,
    ) -> Result<Self, Failure> {
        let policy = Self {
            mode,
            failure_limit,
        };
        if !is_name(service) || !policy.valid() {
            return Err(invalid());
        }
        Ok(policy)
    }

    fn valid(&self) -> bool {
        match self.mode.as_str() {
            "NO" | "ALWAYS" | "UNLESS_STOPPED" => self.failure_limit.is_none(),
            "ON_FAILURE" => self.failure_limit.as_ref().is_none_or(|limit| {
                limit.len() <= 20 && limit.parse::<u64>().is_ok_and(|n| n.to_string() == *limit)
            }),
            _ => false,
        }
    }

    fn display(&self) -> String {
        match self.failure_limit.as_deref() {
            None => self.mode.clone(),
            Some("0") => "ON_FAILURE (no retry limit)".into(),
            Some(n) => format!("ON_FAILURE ({n} retries)"),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Comparison {
    application_id: Uuid,
    device_id: Uuid,
    version: String,
    recorded_at: String,
    service: String,
    before: Option<Policy>,
    after: Policy,
    changed: bool,
    restart_impact: &'static str,
    engine_support: &'static str,
    rollback: &'static str,
}

fn invalid() -> Failure {
    Failure::Usage {
        message:
            "Choose an exact application, machine, version, service and valid restart declaration."
                .into(),
        hint: None,
    }
}

fn uuid(value: &str) -> Result<Uuid, Failure> {
    Uuid::parse_str(value)
        .ok()
        .filter(|id| !id.is_nil() && id.to_string() == value)
        .ok_or_else(invalid)
}

fn unavailable() -> Failure {
    Failure::NotDelivered {
        message: "A verified configuration is unavailable for this installation.".into(),
    }
}

impl Args {
    pub(crate) async fn run(self, hub: &Hub, output: Output) -> Result<(), Failure> {
        output.data(&self.compare(hub).await?, detail)
    }

    pub(crate) async fn compare(self, hub: &Hub) -> Result<Comparison, Failure> {
        let application_id = uuid(&self.application_id)?;
        let device_id = uuid(&self.device_id)?;
        uuid(&self.version)?;
        let after = Policy::proposed(&self.service, self.restart, self.failure_limit)?;
        let row = read(hub, (application_id, device_id))
            .await?
            .configuration
            .ok_or_else(unavailable)?;
        let recorded = row
            .recorded
            .filter(|_| enum_name(&row.state) == "RECORDED")
            .ok_or_else(unavailable)?;
        if recorded.version != self.version {
            return Err(Failure::Conflict {
                message:
                    "The recorded version changed. Read configuration and choose the service again."
                        .into(),
            });
        }
        if chrono::DateTime::parse_from_rfc3339(&recorded.recorded_at).is_err()
            || !(1..=32).contains(&recorded.services.len())
            || !recorded
                .services
                .windows(2)
                .all(|pair| pair[0].service < pair[1].service)
        {
            return Err(unavailable());
        }
        let mut selected = None;
        for entry in recorded.services {
            let policy = entry.restart_policy.map(|value| Policy {
                mode: enum_name(&value.mode),
                failure_limit: value.failure_limit,
            });
            if !is_name(&entry.service) || policy.as_ref().is_some_and(|p| !p.valid()) {
                return Err(unavailable());
            }
            if entry.service == self.service {
                selected = Some(policy);
            }
        }
        let before = selected.ok_or_else(unavailable)?;
        Ok(Comparison {
            application_id,
            device_id,
            version: self.version,
            recorded_at: recorded.recorded_at,
            service: self.service,
            changed: before.as_ref() != Some(&after),
            before,
            after,
            restart_impact: "UNKNOWN",
            engine_support: "UNKNOWN",
            rollback: "UNKNOWN",
        })
    }
}

fn detail(value: &Comparison) -> Table {
    let mut table = Table::record();
    table.pair("Application", value.application_id.to_string());
    table.pair("Machine", value.device_id.to_string());
    table.pair("Version", value.version.as_str());
    table.pair("Recorded", value.recorded_at.as_str());
    table.pair("Service", value.service.as_str());
    table.pair(
        "Recorded policy",
        value
            .before
            .as_ref()
            .map_or_else(|| "No declaration".to_owned(), Policy::display),
    );
    table.pair("Local proposal", value.after.display());
    table.pair(
        "Comparison",
        if value.changed {
            "Different"
        } else {
            "Identical"
        },
    );
    table.pair("Restart impact, engine support and rollback", "Unknown");
    table
}
