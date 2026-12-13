//! Manage packaged Android services through the signed-in hub.
use super::documents::{LinkAndroid, link_android};
use crate::{failure::Failure, invocation::Invocation, output::Table};

#[derive(Debug, clap::Args)]
pub struct AndroidArgs {
    /// Public device key from anima link devices.
    key: String,
    #[arg(value_parser = ["status","deploy-valkey","deploy-caddy","start-valkey","start-caddy","stop-valkey","stop-caddy","start-alpine","stop-alpine"])]
    action: String,
}

impl AndroidArgs {
    /// Inspect a device or confirm a change to one installed service.
    ///
    /// # Errors
    /// Returns the hub refusal or a missing confirmation.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        if self.action != "status" {
            invocation
                .prompter
                .confirm(&format!("Run {} on {}?", self.action, self.key))?;
        }
        let answer = hub
            .run::<LinkAndroid>(link_android::Variables {
                key: self.key,
                action: self.action,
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
                table.pair("Installed", apps.installed.join(", "));
                table.pair("Bundled", apps.bundled.join(", "));
                table.pair("Paused", apps.paused.to_string());
                table
            })
    }
}
