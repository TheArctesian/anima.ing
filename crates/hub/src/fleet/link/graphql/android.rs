//! Operator-only commands for the selected paired device. No shell or app data crosses GraphQL.
use super::{
    Change, Error, FieldError, KEY_CHARS, KEY_RULE, ListedDevice, Refusal, Request, change,
    control_of, invalid, to_graphql,
};
use async_graphql::{Context, Result, SimpleObject};
use serde::Deserialize;

const UNAUDITED: &str =
    "The device acted but the hub could not write its audit entry. Check status before retrying.";

#[derive(Deserialize, SimpleObject)]
pub struct AndroidAppState {
    active: String,
    running: Option<Vec<String>>,
    #[serde(rename = "alpineEnabled")]
    alpine_enabled: Option<bool>,
    installed: Vec<String>,
    bundled: Vec<String>,
    paused: bool,
}

pub(super) async fn apps(
    ctx: &Context<'_>,
    key: String,
    action: String,
) -> Result<AndroidAppState> {
    if key.is_empty() || key.len() > KEY_CHARS {
        return Err(invalid(&[FieldError::new("key", KEY_RULE)]));
    }
    if !matches!(
        action.as_str(),
        "status"
            | "deploy-valkey"
            | "deploy-caddy"
            | "start-valkey"
            | "start-caddy"
            | "stop-valkey"
            | "stop-caddy"
            | "start-alpine"
            | "stop-alpine"
    ) {
        return Err(invalid(&[FieldError::new(
            "action",
            "Choose a supported Android application action.",
        )]));
    }
    let control = control_of(ctx)?;
    ctx.insert_http_header("cache-control", "no-store");
    if action == "status" {
        return control
            .call(Request::AndroidApps {
                key: &key,
                action: &action,
            })
            .await
            .map_err(|e| to_graphql(&e, Some("android")));
    }
    let devices: Vec<ListedDevice> = control
        .call(Request::DevicesList)
        .await
        .map_err(|e| to_graphql(&e, None))?;
    let device = devices
        .into_iter()
        .find(|d| d.key == key)
        .ok_or_else(|| to_graphql(&Error::Refused(Refusal::DeviceUnknown), None))?;
    let audit = action.clone();
    change::run(
        ctx,
        Change {
            call: async move {
                let request = Request::AndroidApps {
                    key: &key,
                    action: &action,
                };
                control.call::<AndroidAppState>(request).await
            },
            field: Some("android"),
            entry_of: move |_: &AndroidAppState| change::android_changed(&device, &audit),
            unwritten: |_: AndroidAppState| std::future::ready(UNAUDITED),
        },
    )
    .await
}
