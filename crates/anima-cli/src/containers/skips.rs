//! `anima containers skip`, `unskip` and `skipped`: the skip of one update (HOST-056, task H319).
//! A skip changes only a record of the hub; nothing on the device changes (UI-033 tier none).

use super::documents::{
    UpdateSkip, UpdateSkipList, UpdateUnskip, update_skip, update_skip_list, update_unskip,
};
use super::updates;
use crate::catalogue::show;
use crate::devices::get::resolve;
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

type Kind = update_skip::UpdateSkipKind;
type Skip = update_skip::UpdateSkipSkipUpdate;
type Listed = update_skip_list::UpdateSkipListUpdateSkips;
type NewerState = super::documents::container_update_list::ContainerImageUpdateState;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Skip one update: the newer image of a tag, or with --entry the pinned version of a
    /// catalogue entry. It is listed again when a different one is found.
    Skip(SkipArgs),
    /// Take back the skip of an update, so that it is listed again.
    Unskip(TargetArgs),
    /// List the updates skipped on a device.
    Skipped(SkippedArgs),
}

impl Command {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Skip(args) => args.run(invocation).await,
            Self::Unskip(args) => args.run(invocation).await,
            Self::Skipped(args) => args.run(invocation).await,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct TargetArgs {
    /// The device's ID or its exact name.
    device: String,
    /// The image as `anima containers updates` shows it; with --entry, the catalogue entry.
    subject: String,
    /// The subject is the identifier of a catalogue entry.
    #[arg(long)]
    entry: bool,
}

#[derive(Debug, clap::Args)]
pub struct SkipArgs {
    #[command(flatten)]
    target: TargetArgs,
    /// The digest to skip, or with --entry the version. Default: the newer digest that
    /// `anima containers updates` shows, or the version that the catalogue pins now.
    #[arg(long, value_name = "DIGEST|VERSION")]
    skipped: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct SkippedArgs {
    /// The device's ID or its exact name.
    device: String,
}

impl TargetArgs {
    /// The target of an MCP tool, as the command line gives it.
    #[must_use]
    pub const fn new(device: String, subject: String, entry: bool) -> Self {
        Self {
            device,
            subject,
            entry,
        }
    }

    const fn kind(&self) -> Kind {
        if self.entry {
            Kind::ENTRY_VERSION
        } else {
            Kind::IMAGE_DIGEST
        }
    }
}

/// The newer digest that the registry gives for the image now, as `containers updates` reads it.
async fn newer_digest(hub: &Hub, device: &str, image: &str) -> Result<String, Failure> {
    updates::fetch(hub, device)
        .await?
        .into_iter()
        .filter(|row| row.image == image && matches!(row.state, NewerState::NEWER_IMAGE))
        .find_map(|row| row.registry_digest)
        .ok_or_else(|| Failure::NotFound {
            message: format!("No container of the device has a newer image of {image}."),
            hint: Some(Hint::run(format!("anima containers updates {device}"))),
        })
}

/// The skip of this update, written by the hub.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown device, or an image with no newer digest when none is
/// given; the hub's refusal of a subject or a value that is not one.
pub async fn skip(
    hub: &Hub,
    target: &TargetArgs,
    skipped: Option<String>,
) -> Result<Skip, Failure> {
    let device_id = resolve(hub, &target.device).await?;
    let skipped = match (skipped, target.entry) {
        (Some(skipped), _) => skipped,
        (None, true) => show::fetch(hub, &target.subject).await?.version,
        (None, false) => newer_digest(hub, &device_id, &target.subject).await?,
    };
    let target = update_skip::UpdateSkipTarget {
        device_id,
        kind: target.kind(),
        subject: target.subject.clone(),
    };
    let variables = update_skip::Variables { target, skipped };
    Ok(hub.run::<UpdateSkip>(variables).await?.skip_update)
}

/// True when the hub removed a skip of this update.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown device; the hub's refusal.
pub async fn unskip(hub: &Hub, target: &TargetArgs) -> Result<bool, Failure> {
    let device_id = resolve(hub, &target.device).await?;
    let kind = match target.kind() {
        Kind::ENTRY_VERSION => update_unskip::UpdateSkipKind::ENTRY_VERSION,
        _ => update_unskip::UpdateSkipKind::IMAGE_DIGEST,
    };
    let target = update_unskip::UpdateSkipTarget {
        device_id,
        kind,
        subject: target.subject.clone(),
    };
    let variables = update_unskip::Variables { target };
    Ok(hub.run::<UpdateUnskip>(variables).await?.unskip_update)
}

/// The skips of the device with this ID or exact name.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown device; the hub's refusal.
pub async fn skipped(hub: &Hub, device: &str) -> Result<Vec<Listed>, Failure> {
    let device_id = resolve(hub, device).await?;
    let variables = update_skip_list::Variables { device_id };
    Ok(hub.run::<UpdateSkipList>(variables).await?.update_skips)
}

/// `IMAGE_DIGEST` as `image digest`.
fn words<T: serde::Serialize>(name: &T) -> String {
    enum_name(name).to_lowercase().replace('_', " ")
}

impl SkipArgs {
    /// Prints the skip or, with `--json`, the K1 `UpdateSkip`.
    ///
    /// # Errors
    /// As [`skip`].
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let made = skip(&invocation.hub()?, &self.target, self.skipped).await?;
        invocation.output.data(&made, |made| {
            let mut table = Table::record();
            table.pair("Skipped", made.skipped.as_str());
            table.pair("Of", made.subject.as_str());
            table.pair("Kind", words(&made.kind).as_str());
            table
        })?;
        invocation
            .output
            .note("It is listed again when a different one is found.");
        Ok(())
    }
}

impl TargetArgs {
    /// Says whether a skip was taken back or, with `--json`, prints `{"unskipped": bool}`.
    ///
    /// # Errors
    /// As [`unskip`].
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let removed = unskip(&invocation.hub()?, &self).await?;
        if invocation.output.json() {
            return invocation
                .output
                .raw(&serde_json::json!({ "unskipped": removed }));
        }
        let sentence = if removed {
            "The update is listed again."
        } else {
            "No skip of this update."
        };
        invocation.output.line(sentence)
    }
}

impl SkippedArgs {
    /// Prints a row for each skip or, with `--json`, the K1 `UpdateSkip` list.
    ///
    /// # Errors
    /// As [`skipped`].
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let found = skipped(&invocation.hub()?, &self.device).await?;
        invocation.output.data(&found, |found| {
            let mut table = Table::new(vec!["KIND", "SUBJECT", "SKIPPED", "SINCE"]);
            for row in found {
                table.row(vec![
                    words(&row.kind).into(),
                    row.subject.as_str().into(),
                    row.skipped.as_str().into(),
                    row.skipped_at.as_str().into(),
                ]);
            }
            table
        })
    }
}
