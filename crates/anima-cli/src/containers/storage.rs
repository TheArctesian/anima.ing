//! `anima containers storage`, `images` and `volumes` read Docker disk usage (HOST-020, H104).

pub mod volume;

use super::documents::{ContainerStorageRead, container_storage_read};
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;
use serde::Serialize;

pub type Storage = container_storage_read::ContainerStorageReadContainerStorage;
type Usage = container_storage_read::ContainerStorageReadContainerStorageUsage;

/// Docker's original inventory and nullable summaries of its standard usage categories (H104).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report<'a> {
    #[serde(flatten)]
    reported: &'a Storage,
    usage_by_type: UsageByType<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UsageByType<'a> {
    images: Option<UsageLine<'a>>,
    containers: Option<UsageLine<'a>>,
    local_volumes: Option<UsageLine<'a>>,
    build_cache: Option<UsageLine<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UsageLine<'a> {
    total_count: i64,
    active_count: i64,
    size: Option<&'a str>,
    reclaimable: Option<&'a str>,
}

impl<'a> Report<'a> {
    #[must_use]
    pub fn new(reported: &'a Storage) -> Self {
        let summary = |kind| {
            reported
                .usage
                .iter()
                .find(|row| row.type_ == kind)
                .map(UsageLine::from)
        };
        Self {
            reported,
            usage_by_type: UsageByType {
                images: summary("Images"),
                containers: summary("Containers"),
                local_volumes: summary("Local Volumes"),
                build_cache: summary("Build Cache"),
            },
        }
    }
}

impl<'a> From<&'a Usage> for UsageLine<'a> {
    fn from(row: &'a Usage) -> Self {
        Self {
            total_count: row.total_count,
            active_count: row.active_count,
            size: reported_size(&row.size),
            reclaimable: reported_size(&row.reclaimable),
        }
    }
}

pub(super) fn reported_size(text: &str) -> Option<&str> {
    let value = text.trim();
    (!value.is_empty() && !value.eq_ignore_ascii_case("N/A")).then_some(text)
}

/// The digits of an image identifier the table shows, as `docker image ls` does.
const SHORT_ID: usize = 12;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// List the images of a device, with the size of each and the space a clean-up can free.
    Images(StorageArgs),
    /// List the volumes of a device, with the size of each and the space a clean-up can free.
    Volumes(StorageArgs),
    /// Show one exact volume and the consumer identities from the same storage read.
    Volume(volume::VolumeArgs),
    /// Show Docker's disk usage, estimated reclaimable space, images and volumes for a device.
    Storage(StorageArgs),
}

impl Command {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Images(args) => args.images(invocation).await,
            Self::Volumes(args) => args.volumes(invocation).await,
            Self::Volume(args) => args.run(invocation).await,
            Self::Storage(args) => args.report(invocation).await,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct StorageArgs {
    /// The device's ID or its exact name.
    device: String,
}

/// The images and the volumes of the device with this ID or exact name.
///
/// # Errors
/// [`Failure::NotFound`] for an unknown device; the hub's refusal.
pub async fn fetch(hub: &Hub, device: &str) -> Result<Storage, Failure> {
    let device_id = resolve(hub, device).await?;
    fetch_on(hub, &device_id).await
}

pub(super) async fn fetch_on(hub: &Hub, device_id: &str) -> Result<Storage, Failure> {
    let variables = container_storage_read::Variables {
        device_id: device_id.to_owned(),
    };
    Ok(hub
        .run::<ContainerStorageRead>(variables)
        .await?
        .container_storage)
}

impl StorageArgs {
    /// Prints a row for each image or, with `--json`, the K1 `ContainerImage` list.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; the hub's refusal when the device has no
    /// SSH credential, has no Docker or does not answer.
    pub async fn images(self, invocation: &Invocation) -> Result<(), Failure> {
        let found = fetch(&invocation.hub()?, &self.device).await?;
        invocation.output.data(&found.images, images_table)?;
        reclaimable(invocation, &found, "Images");
        Ok(())
    }

    /// Prints a row for each volume or, with `--json`, the K1 `ContainerVolume` list.
    ///
    /// # Errors
    /// As [`Self::images`].
    pub async fn volumes(self, invocation: &Invocation) -> Result<(), Failure> {
        let found = fetch(&invocation.hub()?, &self.device).await?;
        invocation.output.data(&found.volumes, volumes_table)?;
        reclaimable(invocation, &found, "Local Volumes");
        Ok(())
    }

    /// Prints the usage summary, or with `--json` the summary and full Docker inventory.
    ///
    /// # Errors
    /// As [`Self::images`].
    pub async fn report(self, invocation: &Invocation) -> Result<(), Failure> {
        let found = fetch(&invocation.hub()?, &self.device).await?;
        invocation
            .output
            .data(&Report::new(&found), |_| usage_table(&found.usage))
    }
}

fn usage_table(found: &[Usage]) -> Table {
    let mut table = Table::new(vec!["TYPE", "TOTAL", "ACTIVE", "SIZE", "RECLAIMABLE"]);
    for row in found {
        table.row(vec![
            row.type_.as_str().into(),
            row.total_count.to_string().into(),
            row.active_count.to_string().into(),
            reported_size(&row.size).unwrap_or("Not reported").into(),
            reported_size(&row.reclaimable)
                .unwrap_or("Not reported")
                .into(),
        ]);
    }
    table
}

/// Says, apart from the rows, how much space a clean-up of this type can free.
fn reclaimable(invocation: &Invocation, found: &Storage, kind: &str) {
    if invocation.output.json() {
        return;
    }
    if let Some(usage) = found.usage.iter().find(|usage| usage.type_ == kind) {
        invocation.output.note(&format!(
            "{kind}: {} in use by Docker, {} can be freed. Anima removes nothing here.",
            usage.size, usage.reclaimable
        ));
    }
}

/// The names of the containers, with how many more Docker counts when the hub found not
/// all of them; the number alone when it found none.
fn users(count: Option<i64>, names: &[String]) -> String {
    let found = i64::try_from(names.len()).unwrap_or(i64::MAX);
    match count {
        _ if names.is_empty() => count.map_or_else(|| "-".to_owned(), |count| count.to_string()),
        Some(count) if count > found => format!("{} (+{})", names.join(", "), count - found),
        _ => names.join(", "),
    }
}

fn images_table(
    found: &Vec<container_storage_read::ContainerStorageReadContainerStorageImages>,
) -> Table {
    let mut table = Table::new(vec![
        "ID",
        "REPOSITORY",
        "TAG",
        "SIZE",
        "UNIQUE",
        "CONTAINERS",
    ]);
    for row in found {
        let digits = row.id.trim_start_matches("sha256:");
        table.row(vec![
            digits.get(..SHORT_ID).unwrap_or(digits).into(),
            row.repository.as_deref().unwrap_or("<none>").into(),
            row.tag.as_deref().unwrap_or("<none>").into(),
            row.size.as_str().into(),
            row.unique_size.as_str().into(),
            users(row.container_count, &row.containers).into(),
        ]);
    }
    table
}

fn volumes_table(
    found: &Vec<container_storage_read::ContainerStorageReadContainerStorageVolumes>,
) -> Table {
    let mut table = Table::new(vec!["NAME", "DRIVER", "SIZE", "CONTAINERS"]);
    for row in found {
        table.row(vec![
            row.name.as_str().into(),
            row.driver.as_str().into(),
            row.size.as_str().into(),
            users(row.container_count, &row.containers).into(),
        ]);
    }
    table
}
