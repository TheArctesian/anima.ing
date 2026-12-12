//! Exact disposable threshold reads and inert Browser review handoffs.

pub(crate) mod transport;

use serde_json::Value;
use uuid::Uuid;

use crate::{
    failure::Failure,
    invocation::Invocation,
    output::{Cell, Table, text::enum_name},
};

use transport::{Change, Observation};

#[derive(Debug, clap::Subcommand)]
pub enum ThresholdCommand {
    /// Read the saved CPU and memory threshold observations for one exact device.
    List {
        /// Exact device UUID.
        device: Uuid,
    },
    /// Record one inert change for independent Browser review.
    Prepare {
        /// Exact device UUID.
        device: Uuid,
        /// Caller UUID to reuse for the same preparation after a lost response.
        #[arg(long)]
        request_id: Uuid,
        #[command(subcommand)]
        change: Change,
    },
    /// Read the exact request or receipt as its originating credential.
    Status {
        /// Request UUID returned by prepare.
        request: Uuid,
    },
}

impl ThresholdCommand {
    /// # Errors
    /// The Hub refused this credential, scope or exact request.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        match self {
            Self::List { device } => {
                let observed = transport::list(&hub, device).await?;
                invocation.output.data(&observed, observations)
            }
            Self::Prepare {
                device,
                request_id,
                change,
            } => {
                let request = transport::prepare(&hub, (device, request_id), change).await?;
                invocation.output.data(&request, receipt)
            }
            Self::Status { request } => {
                let result = transport::status(&hub, request).await?;
                invocation.output.data(&result, receipt)
            }
        }
    }
}

fn observations(result: &Observation) -> Table {
    if result.alerts.is_empty() {
        let mut table = Table::record();
        table.pair("Device", result.device_id.to_string());
        table.pair("Threshold rules", "None");
        return table;
    }
    let mut table = Table::new(vec![
        "METRIC",
        "THRESHOLD",
        "EVIDENCE",
        "SLOTS",
        "OBSERVED",
        "INCIDENT",
        "DELIVERY",
        "MUTE UNTIL",
    ]);
    for alert in &result.alerts {
        let threshold = format!(
            "{}.{:02}%",
            alert.threshold_basis_points / 100,
            alert.threshold_basis_points % 100
        );
        let slots = format!(
            "{}/{}",
            alert.evidence.observed_slots, alert.evidence.expected_slots
        );
        table.row(vec![
            Cell::new(&enum_name(&alert.metric)),
            Cell::new(&threshold),
            Cell::new(&enum_name(&alert.evidence.state)),
            Cell::new(&slots),
            Cell::new(alert.evidence.observed_at.as_deref().unwrap_or("—")),
            Cell::new(
                alert
                    .incident
                    .as_ref()
                    .map_or("—", |incident| incident.opened_window_end.as_str()),
            ),
            Cell::new(if alert.delivery_muted {
                "Muted"
            } else {
                "Unmuted"
            }),
            Cell::new(alert.mute_until.as_deref().unwrap_or("—")),
        ]);
    }
    table
}

fn receipt(result: &Value) -> Table {
    let mut table = Table::record();
    for (label, key) in [
        ("Request", "id"),
        ("Device", "deviceId"),
        ("Revision", "revision"),
        ("Rule", "ruleId"),
        ("Rule revision", "ruleRevision"),
        ("Operation", "operation"),
        ("State", "state"),
        ("Expires", "expiresAt"),
        ("Review", "reviewPath"),
    ] {
        if let Some(value) = result[key].as_str() {
            table.pair(label, value);
        }
    }
    table
}
