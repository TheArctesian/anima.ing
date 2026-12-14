//! Manage packaged Android services through the signed-in hub.
use super::documents::{LinkAndroid, link_android};
use crate::{failure::Failure, invocation::Invocation, output::Table};

#[derive(Debug, clap::Args)]
pub struct AndroidArgs {
    /// Public device key from anima link devices.
    key: String,
    #[arg(value_parser = ["status","deploy-valkey","deploy-caddy","start-valkey","start-caddy","stop-valkey","stop-caddy","start-alpine","stop-alpine","submit-job","jobs","cancel-job"])]
    action: String,
    /// Ordered Alpine transformations, e.g. lower,sort,unique.
    #[arg(long, value_delimiter = ',', required_if_eq("action", "submit-job"))]
    steps: Vec<String>,
    /// UTF-8 input file (up to 4096 bytes).
    #[arg(long)]
    input: Option<std::path::PathBuf>,
    /// Receipt ID to cancel.
    #[arg(long, required_if_eq("action", "cancel-job"))]
    job_id: Option<String>,
}

impl AndroidArgs {
    /// Inspect a device or confirm a change to one installed service.
    ///
    /// # Errors
    /// Returns the hub refusal or a missing confirmation.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let job = match self.action.as_str() {
            "submit-job" => Some(link_android::AlpineJobInput {
                id: uuid::Uuid::new_v4().to_string(),
                steps: self.steps,
                input: read_input(self.input.as_deref())?,
            }),
            "cancel-job" => Some(link_android::AlpineJobInput {
                id: self.job_id.unwrap_or_default(),
                steps: vec![],
                input: String::new(),
            }),
            _ => None,
        };
        if !matches!(self.action.as_str(), "status" | "jobs") {
            invocation
                .prompter
                .confirm(&format!("Run {} on {}?", self.action, self.key))?;
        }
        let answer = hub
            .run::<LinkAndroid>(link_android::Variables {
                key: self.key,
                action: self.action,
                job,
            })
            .await?;
        invocation
            .output
            .data(&answer.android_applications, |apps| {
                let mut table = Table::record();
                table.pair(
                    "Active",
                    apps.running
                        .as_ref()
                        .map_or_else(|| apps.active.clone(), |names| names.join(", ")),
                );
                if let Some(enabled) = apps.alpine_enabled {
                    table.pair("Alpine jobs", enabled.to_string());
                }
                for receipt in apps.jobs.iter().flatten() {
                    table.pair(
                        "Job",
                        format!(
                            "{} · {} · {}/{}",
                            receipt.id,
                            receipt.state,
                            receipt.completed,
                            receipt.steps.len()
                        ),
                    );
                    table.pair("Output (base64)", receipt.output.as_str());
                }
                table.pair("Installed", apps.installed.join(", "));
                table.pair("Bundled", apps.bundled.join(", "));
                table.pair("Paused", apps.paused.to_string());
                table
            })
    }
}

fn read_input(path: Option<&std::path::Path>) -> Result<String, Failure> {
    use std::io::Read;
    let Some(path) = path else {
        return Ok(String::new());
    };
    let mut text = String::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(4097).read_to_string(&mut text))
        .map_err(|e| Failure::Input {
            what: "Alpine input".into(),
            reason: e.to_string(),
        })?;
    if text.len() > 4096 {
        return Err(Failure::Usage {
            message: "Alpine input exceeds 4096 bytes.".into(),
            hint: None,
        });
    }
    Ok(text)
}
