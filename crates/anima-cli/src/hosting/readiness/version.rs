//! R-122 reports the version in the last batch, even when that batch is stale. Beside a stale
//! version, R-364 names what the daemon waits for from a person at the machine.

use graphql_client::GraphQLQuery;
use serde::Serialize;

use super::Observation;
use crate::daemons::need::need_words;
use crate::output::text::enum_name;
use crate::output::{Cell, Table, Tone};
use crate::{failure::Failure, hub::Hub};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/readiness/version.graphql",
    variables_derives = "Debug"
)]
struct HostingDaemonVersion;

use hosting_daemon_version::{HostingDaemonVersionDevice, MetricsSource, Variables};

const STALE: &str = "DAEMON_STALE";

/// The separate version read of one machine.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DaemonReport {
    daemon_version: Observation<String>,
    /// The K1 `DaemonNeed`, only beside `DAEMON_STALE`, the state whose correction it names (T5
    /// of H176). Beside a fresh report it shows once that report goes stale, within 25 s (R-364).
    daemon_need: Option<String>,
}

impl DaemonReport {
    const fn alone(daemon_version: Observation<String>) -> Self {
        Self {
            daemon_version,
            daemon_need: None,
        }
    }

    pub(super) fn rows(&self, table: &mut Table) {
        table.pair(
            "Daemon version at last check",
            self.daemon_version.show(Clone::clone),
        );
        if let Some(need) = &self.daemon_need {
            table.pair("Daemon needs", Cell::toned(need_words(need), Tone::Bad));
        }
    }
}

fn unavailable(code: &'static str, reason: &str) -> Observation<String> {
    Observation::Unavailable {
        code,
        reason: reason.to_owned(),
    }
}

/// Keep this read independent so an older Hub cannot hide the rest of readiness.
pub(super) async fn read(hub: &Hub, id: &str) -> DaemonReport {
    let result = hub
        .run::<HostingDaemonVersion>(Variables { id: id.to_owned() })
        .await;
    let response = match result {
        Ok(response) => response,
        Err(error) => {
            let code = Failure::from(error).code();
            return DaemonReport::alone(unavailable(code, "Daemon version unavailable."));
        }
    };
    let Some(device) = response.device.filter(|device| device.id == id) else {
        return DaemonReport::alone(unavailable("NOT_FOUND", "Machine unavailable."));
    };
    let need = device.daemon_need.as_ref().map(enum_name);
    let daemon_version = version(device);
    let stale = matches!(daemon_version, Observation::Unavailable { code: STALE, .. });
    DaemonReport {
        daemon_version,
        daemon_need: need.filter(|_| stale),
    }
}

fn version(device: HostingDaemonVersionDevice) -> Observation<String> {
    match device.metrics_source {
        MetricsSource::DAEMON if device.metrics_stale => {
            return unavailable(
                STALE,
                "No fresh daemon report. Refresh after the next report.",
            );
        }
        MetricsSource::DAEMON => {}
        MetricsSource::SSH | MetricsSource::NONE => {
            return unavailable(
                "NON_DAEMON_SOURCE",
                "This machine does not report metrics through a daemon.",
            );
        }
        MetricsSource::Other(_) => return unavailable("UNKNOWN_SOURCE", "Unknown metrics source."),
    }
    match device.daemon_version {
        None => Observation::NotReported,
        Some(value) if valid(&value) => Observation::Observed { value },
        Some(_) => unavailable("INVALID_VERSION", "Invalid daemon version."),
    }
}

// K8 permits at most 64 ASCII bytes and requires a leading digit.
fn valid(value: &str) -> bool {
    value.len() <= 64
        && value.as_bytes().first().is_some_and(u8::is_ascii_digit)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+'))
}
