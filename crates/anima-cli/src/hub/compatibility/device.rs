//! R-790. A hub older than R-897 or OS5-A7 rejects the device reads during validation, before
//! they run, for the members it does not know. Retry only those reads, with the same token and
//! variables, and read the answer into the full response: the members the hub lacks are null.
use graphql_client::GraphQLQuery;

use super::legacy_required;
use crate::{
    daemons::documents::{DaemonStatus, LegacyDaemonStatus, daemon_status, legacy_daemon_status},
    devices::documents::{DeviceGet, LegacyDeviceGet, device_get, legacy_device_get},
    hub::{Hub, HubError, answer, encode},
};

impl Hub {
    pub(crate) async fn read_device(
        &self,
        variables: device_get::Variables,
    ) -> Result<device_get::ResponseData, HubError> {
        let body = <DeviceGet as GraphQLQuery>::build_query(variables);
        let (status, bytes) = self.post(encode(&body)).await?;
        if legacy_required(status, &bytes, false, |message| {
            matches!(
                message,
                r#"Unknown field "daemonBuild" on type "Device"."#
                    | r#"Unknown field "expectedOfflineUntil" on type "Device"."#
                    | r#"Unknown field "osUpdate" on type "Device"."#
            )
        }) {
            let legacy =
                <LegacyDeviceGet as GraphQLQuery>::build_query(legacy_device_get::Variables {
                    id: body.variables.id,
                });
            return self.send(&legacy).await;
        }
        answer::read(status, &bytes)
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
