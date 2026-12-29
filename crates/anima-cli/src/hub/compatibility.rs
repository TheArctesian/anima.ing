//! Negotiate older GraphQL schemas before reducing errors (THR-172, H128).
mod device;
mod history;

use crate::capabilities::documents::{
    LegacyCapabilityList, capability_list, legacy_capability_list,
};
use graphql_client::{GraphQLQuery, QueryBody};
use serde_json::Value;

use super::{Hub, HubError, answer, encode};

impl Hub {
    pub(crate) async fn send_capabilities(
        &self,
        body: &QueryBody<capability_list::Variables>,
    ) -> Result<capability_list::ResponseData, HubError> {
        let (status, bytes) = self.post(encode(body)).await?;
        if legacy_required(status, &bytes, false, |message| {
            matches!(
                message,
                "Unknown field \"mobileTools\" on type \"DeviceCapabilities\"."
                    | "Cannot query field \"mobileTools\" on type \"DeviceCapabilities\"."
            )
        }) {
            let legacy = <LegacyCapabilityList as GraphQLQuery>::build_query(
                legacy_capability_list::Variables {
                    tool: body.variables.tool.clone(),
                    build_target: body.variables.build_target.clone(),
                },
            );
            return self.send(&legacy).await;
        }
        answer::read(status, &bytes)
    }
}

fn legacy_required(status: u16, bytes: &[u8], single: bool, permitted: fn(&str) -> bool) -> bool {
    if !matches!(status, 200 | 400) {
        return false;
    }
    let Ok(Value::Object(envelope)) = serde_json::from_slice::<Value>(bytes) else {
        return false;
    };
    if envelope
        .keys()
        .any(|key| !matches!(key.as_str(), "data" | "errors" | "extensions"))
    {
        return false;
    }
    if envelope
        .get("extensions")
        .is_some_and(|value| !value.is_object() || value.get("code").is_some())
    {
        return false;
    }
    if envelope.get("data").is_some_and(|value| !value.is_null()) {
        return false;
    }
    let Some(Value::Array(errors)) = envelope.get("errors") else {
        return false;
    };
    (!single || errors.len() == 1)
        && !errors.is_empty()
        && errors
            .iter()
            .all(|error| validation_error(error, permitted))
}

fn validation_error(error: &Value, permitted: fn(&str) -> bool) -> bool {
    let Some(error) = error.as_object() else {
        return false;
    };
    if error.get("path").is_some_and(|value| !value.is_null()) {
        return false;
    }
    if !locations_fit(error.get("locations")) {
        return false;
    }
    match error.get("extensions") {
        None | Some(Value::Null) => {}
        Some(Value::Object(extensions)) if !extensions.contains_key("code") => {}
        _ => return false,
    }
    error
        .get("message")
        .and_then(Value::as_str)
        .is_some_and(permitted)
}

fn locations_fit(value: Option<&Value>) -> bool {
    #[derive(serde::Deserialize)]
    struct Location {
        line: u32,
        column: u32,
    }
    value.is_none_or(|value| {
        serde_json::from_value::<Vec<Location>>(value.clone()).is_ok_and(|locations| {
            !locations.is_empty()
                && locations
                    .iter()
                    .all(|location| location.line > 0 && location.column > 0)
        })
    })
}
