//! `anima catalogue updates` and `anima catalogue diff` (HOST-065, HOST-066, HOST-068, HOST-057;
//! tasks H317 and H320): the applications installed on a device from the catalogue, the update
//! that the catalogue offers each one, its version notes and the change of its recipe files.
//! Read only: nothing changes on the device. The recipe files hold no secret, and the hub never
//! holds the environment file of the machine.

use std::fmt::Write as _;

use schemars::JsonSchema;
use serde::Deserialize;

use super::documents::{CatalogueUpdates, catalogue_updates};
use crate::devices::get::resolve;
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;

pub type Application = catalogue_updates::CatalogueUpdatesCatalogueApplications;
pub type Update = catalogue_updates::CatalogueUpdatesCatalogueApplicationsUpdate;
type State = catalogue_updates::CatalogueApplicationState;

#[derive(Debug, clap::Args, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdatesArgs {
    /// The device's ID or its exact name.
    pub device: String,
}

#[derive(Debug, clap::Args, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiffArgs {
    /// The device's ID or its exact name.
    pub device: String,
    /// The application ID, or the entry, as `anima catalogue updates` shows them.
    pub application: String,
}

/// The applications that the hub installed on the device from the catalogue.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown device; the hub's refusal.
pub async fn fetch(hub: &Hub, device: &str) -> Result<Vec<Application>, Failure> {
    let device_id = resolve(hub, device).await?;
    let variables = catalogue_updates::Variables { device_id };
    Ok(hub
        .run::<CatalogueUpdates>(variables)
        .await?
        .catalogue_applications)
}

/// The one application of the device with this application ID or entry.
///
/// # Errors
/// As [`fetch`]; [`Failure::NotFound`] when none matches.
pub async fn find(hub: &Hub, args: &DiffArgs) -> Result<Application, Failure> {
    let wanted = args.application.as_str();
    fetch(hub, &args.device)
        .await?
        .into_iter()
        .find(|one| one.application_id == wanted || one.entry_id == wanted)
        .ok_or_else(|| Failure::NotFound {
            message: format!("No application of the device was installed from {wanted}."),
            hint: Some(Hint::run(format!(
                "anima catalogue updates {}",
                args.device
            ))),
        })
}

/// The state in a few words.
fn state(application: &Application) -> &'static str {
    match application.state {
        State::UP_TO_DATE => "up to date",
        State::UPDATE => "update",
        State::SKIPPED => "skipped",
        State::LEFT_CATALOGUE => "left the catalogue",
        State::Other(_) => "not known",
    }
}

/// The version on offer, with its revision; `-` when none is.
fn offered(application: &Application) -> String {
    (application.update.as_ref()).map_or_else(
        || "-".to_owned(),
        |update| format!("{} (revision {})", update.version, update.revision),
    )
}

/// What a person must know besides the offer: a deprecation, or an entry that left the catalogue.
fn note(application: &Application) -> String {
    if matches!(application.state, State::LEFT_CATALOGUE) {
        return "No longer in the catalogue. It keeps running, with no updates.".to_owned();
    }
    match &application.deprecated {
        Some(deprecated) => match &deprecated.replacement {
            Some(replacement) => format!("Deprecated: {} Use {}.", deprecated.note, replacement.id),
            None => format!("Deprecated: {}", deprecated.note),
        },
        None => String::new(),
    }
}

fn table(found: &Vec<Application>) -> Table {
    let mut table = Table::new(vec![
        "APPLICATION",
        "ENTRY",
        "VERSION",
        "STATE",
        "OFFERED",
        "NOTE",
    ]);
    for one in found {
        table.row(vec![
            one.application_id.as_str().into(),
            one.entry_id.as_str().into(),
            format!("{} (revision {})", one.version, one.revision).into(),
            state(one).into(),
            offered(one).into(),
            note(one).into(),
        ]);
    }
    table
}

/// The notes, then the unified diff of each changed recipe file.
#[must_use]
pub fn review_text(update: &Update) -> String {
    let mut text = String::new();
    for note in &update.notes {
        let _ = writeln!(text, "Version {}: {}", note.version, note.note);
    }
    if !update.notes.is_empty() {
        text.push('\n');
    }
    if update.changes.is_empty() {
        text.push_str("No recipe file changes.\n");
    }
    for change in &update.changes {
        text.push_str(&change.diff);
    }
    text
}

impl UpdatesArgs {
    /// Prints a row for each application or, with `--json`, the K1 `CatalogueApplication` list.
    ///
    /// # Errors
    /// As [`fetch`].
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let found = fetch(&invocation.hub()?, &self.device).await?;
        invocation.output.data(&found, table)?;
        if found.iter().any(|one| one.update.is_some()) {
            let hint = format!("anima catalogue diff {} <application>", self.device);
            invocation
                .output
                .note(&format!("Notes and changes: {hint}"));
        }
        Ok(())
    }
}

impl DiffArgs {
    /// Prints the version notes and the unified diff of the recipe files of the offered update
    /// or, with `--json`, the K1 `CatalogueApplication`.
    ///
    /// # Errors
    /// As [`find`].
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let application = find(&invocation.hub()?, &self).await?;
        if invocation.output.json() {
            return invocation.output.data(&application, |_| Table::record());
        }
        let Some(update) = &application.update else {
            let reason = if matches!(application.state, State::LEFT_CATALOGUE) {
                note(&application)
            } else {
                format!(
                    "No update: {} is {}.",
                    application.name,
                    state(&application)
                )
            };
            return invocation.output.line(&reason);
        };
        let title = format!(
            "{} {} to {}",
            application.name, application.version, update.version
        );
        invocation.output.line(&title)?;
        invocation.output.line("")?;
        invocation.output.file(&review_text(update))
    }
}
