//! R-122 reports the version in the last batch, even when that batch is stale.

use graphql_client::GraphQLQuery;

use super::Observation;
use crate::{failure::Failure, hub::Hub};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/readiness/version.graphql",
    variables_derives = "Debug"
)]
struct HostingDaemonVersion;

use hosting_daemon_version::{MetricsSource, Variables};

fn unavailable(code: &'static str, reason: &str) -> Observation<String> {
    Observation::Unavailable {
        code,
        reason: reason.to_owned(),
    }
}

/// Keep this read independent so an older Hub cannot hide the rest of readiness.
pub(super) async fn read(hub: &Hub, id: &str) -> Observation<String> {
    let result = hub
        .run::<HostingDaemonVersion>(Variables { id: id.to_owned() })
        .await;
    let response = match result {
        Ok(response) => response,
        Err(error) => {
            return unavailable(Failure::from(error).code(), "Daemon version unavailable.");
        }
    };
    let Some(device) = response.device.filter(|device| device.id == id) else {
        return unavailable("NOT_FOUND", "Machine unavailable.");
    };
    match device.metrics_source {
        MetricsSource::DAEMON if device.metrics_stale => {
            return unavailable(
                "DAEMON_STALE",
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
