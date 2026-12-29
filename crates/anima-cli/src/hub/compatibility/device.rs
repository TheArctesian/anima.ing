//! R-790. A hub older than R-897, OS5-A7 or R-911 rejects the device reads during validation,
//! before they run, for the members it does not know. Retry only those reads, with the same token
//! and variables, and read the answer into the full response.
use graphql_client::GraphQLQuery;
use serde_json::{Value, json};

use super::legacy_required;
use crate::{
    daemons::documents::{DaemonStatus, LegacyDaemonStatus, daemon_status, legacy_daemon_status},
    devices::documents::{
        DeviceGet, DeviceMachineCheck, LegacyDeviceGet, device_get, device_machine_check,
        legacy_device_get,
    },
    hub::{Hub, HubError, answer, encode},
};

/// The members of `Device` that `LegacyDeviceGet` leaves out: R-897, OS5-A7, R-911 (RA-075,
/// RA-069) and the setting "Keep awake" (K8 Section 15).
const NEWER_MEMBERS: [&str; 6] = [
    "daemonBuild",
    "expectedOfflineUntil",
    "osUpdate",
    "macAddressSource",
    "qualityPreset",
    "keepAwake",
];

impl Hub {
    pub(crate) async fn read_device(
        &self,
        variables: device_get::Variables,
    ) -> Result<device_get::ResponseData, HubError> {
        let body = <DeviceGet as GraphQLQuery>::build_query(variables);
        let (status, bytes) = self.post(encode(&body)).await?;
        if legacy_required(status, &bytes, false, newer_member) {
            let legacy =
                <LegacyDeviceGet as GraphQLQuery>::build_query(legacy_device_get::Variables {
                    id: body.variables.id,
                });
            let mut older: Value = self.send(&legacy).await?;
            // A hub before R-911 has no preset; the gateway gives its sessions Balanced (K4).
            if let Some(device) = older.get_mut("device").and_then(Value::as_object_mut) {
                device.insert("qualityPreset".to_owned(), Value::from("BALANCED"));
                // A hub without the setting tells no daemon to keep its computer awake.
                let never = json!({ "chosen": null, "effective": "NEVER", "state": null });
                device.insert("keepAwake".to_owned(), never);
            }
            return serde_json::from_value(older).map_err(|_| HubError::Malformed { status });
        }
        answer::read(status, &bytes)
    }

    /// The machine check of a device (AOS-048); `None` also from a hub that does not know it.
    pub(crate) async fn read_machine_check(
        &self,
        id: String,
    ) -> Result<Option<device_machine_check::DeviceMachineCheckDeviceMachineCheck>, HubError> {
        let body =
            <DeviceMachineCheck as GraphQLQuery>::build_query(device_machine_check::Variables {
                id,
            });
        let (status, bytes) = self.post(encode(&body)).await?;
        if legacy_required(status, &bytes, true, |message| {
            message == r#"Unknown field "machineCheck" on type "Device"."#
        }) {
            return Ok(None);
        }
        let answer: device_machine_check::ResponseData = answer::read(status, &bytes)?;
        Ok(answer.device.and_then(|device| device.machine_check))
    }

    pub(crate) async fn read_daemon_status(
        &self,
        variables: daemon_status::Variables,
    ) -> Result<daemon_status::ResponseData, HubError> {
        let body = <DaemonStatus as GraphQLQuery>::build_query(variables);
        let (status, bytes) = self.post(encode(&body)).await?;
        if legacy_required(status, &bytes, true, |message| {
            message == r#"Unknown field "daemonBuild" on type "Device"."#
        }) {
            let legacy = <LegacyDaemonStatus as GraphQLQuery>::build_query(
                legacy_daemon_status::Variables {
                    id: body.variables.id,
                },
            );
            return self.send(&legacy).await;
        }
        answer::read(status, &bytes)
    }
}

fn newer_member(message: &str) -> bool {
    NEWER_MEMBERS
        .iter()
        .any(|member| message == format!(r#"Unknown field "{member}" on type "Device"."#))
}
