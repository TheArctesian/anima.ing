//! Operator-only commands for the selected paired device. Only bounded pipelines run on the device.
use super::{
    Change, Error, FieldError, KEY_CHARS, KEY_RULE, ListedDevice, Refusal, Request, change,
    control_of, invalid, to_graphql,
};
use async_graphql::{Context, Result, SimpleObject};
use serde::Deserialize;

#[derive(async_graphql::InputObject, serde::Serialize)]
pub struct AlpineJobInput {
    id: String,
    steps: Vec<String>,
    input: String,
}

impl AlpineJobInput {
    fn valid(&self, action: &str) -> bool {
        uuid::Uuid::parse_str(&self.id).is_ok_and(|id| id.to_string() == self.id)
            && match action {
                "cancel-job" => self.steps.is_empty() && self.input.is_empty(),
                "submit-job" => {
                    (1..=16).contains(&self.steps.len())
                        && self.input.len() <= 4096
                        && self.steps.iter().all(|s| {
                            matches!(
                                s.as_str(),
                                "sort"
                                    | "unique"
                                    | "counts"
                                    | "lines"
                                    | "words"
                                    | "bytes"
                                    | "upper"
                                    | "lower"
                                    | "reverse"
                                    | "sha256"
                                    | "base64"
                                    | "gzip"
                            )
                        })
                }
                _ => false,
            }
    }
}

#[derive(Deserialize, SimpleObject)]
struct AlpineJob {
    id: String,
    steps: Vec<String>,
    state: String,
    completed: i32,
    output: String,
}

const UNAUDITED: &str =
    "The device acted but the hub could not write its audit entry. Check status before retrying.";

#[derive(Deserialize, SimpleObject)]
pub struct AndroidAppState {
    jobs: Option<Vec<AlpineJob>>,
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
    job: Option<AlpineJobInput>,
) -> Result<AndroidAppState> {
    validate(&key, &action, job.as_ref())?;
    let job = job.map(|spec| serde_json::json!(spec));
    let control = control_of(ctx)?;
    ctx.insert_http_header("cache-control", "no-store");
    if matches!(action.as_str(), "status" | "jobs") {
        return control
            .call(Request::AndroidApps {
                key: &key,
                action: &action,
                job: job.as_ref(),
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
                    job: job.as_ref(),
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

fn validate(key: &str, action: &str, job: Option<&AlpineJobInput>) -> Result<()> {
    if key.is_empty() || key.len() > KEY_CHARS {
        return Err(invalid(&[FieldError::new("key", KEY_RULE)]));
    }
    if let Some(spec) = job {
        if !spec.valid(action) {
            return Err(invalid(&[FieldError::new(
                "job",
                "Check the job ID, steps and input size.",
            )]));
        }
    } else if !matches!(
        action,
        "status"
            | "jobs"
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
    Ok(())
}
