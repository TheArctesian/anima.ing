//! The shortest way to the credentials of a provider (CVM-036), as the hub tells it.

use cloud_setups::{CloudSetupsCloudProviders as Known, CloudSetupsCloudProvidersSetups as Setup};

use crate::cloud::documents::{CloudSetups, cloud_setups};
use crate::hub::Hub;
use crate::invocation::Invocation;

/// The ways of one provider; none from a hub that is older than them.
pub struct Setups(Option<Known>);

impl Setups {
    pub async fn read(hub: &Hub, provider: &str) -> Self {
        let answer = hub.run::<CloudSetups>(cloud_setups::Variables).await;
        let known = answer.ok().map(|answer| answer.cloud_providers);
        Self(known.into_iter().flatten().find(|one| one.key == provider))
    }

    /// Whether the hub finds the value of the field in a pasted text.
    pub fn is_pasted(&self, field: &str) -> bool {
        (self.0.iter())
            .flat_map(|known| &known.fields)
            .any(|one| one.key == field && one.pasted)
    }

    /// Shows the page, the rights and the command before the first question.
    pub fn show(&self, invocation: &Invocation) {
        for setup in self.0.iter().flat_map(|known| &known.setups) {
            invocation.before_question(&text(setup));
        }
    }
}

fn text(setup: &Setup) -> String {
    let mut lines: Vec<String> = Vec::new();
    let place = setup
        .choice
        .as_deref()
        .map(|choice| format!("For {choice}: "));
    if let Some(page) = &setup.page {
        lines.push(format!("{}{page}", place.unwrap_or_default()));
    }
    lines.extend(setup.steps.iter().cloned());
    if !setup.rights.is_empty() {
        lines.push(format!("Rights: {}", setup.rights.join(", ")));
    }
    if let Some(command) = &setup.command {
        lines.push(format!("Command: {command}"));
    }
    lines.join("\n")
}
