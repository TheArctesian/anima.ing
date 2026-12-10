//! `anima catalogue profiles`: the GPU hardware profiles of Anima OS (AOS-051).

use super::documents::{CatalogueProfiles, catalogue_profiles};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;

pub type Profile = catalogue_profiles::CatalogueProfilesHardwareProfiles;

#[derive(Debug, clap::Args)]
pub struct ProfilesArgs {}

/// Each profile that the hub lists.
///
/// # Errors
/// The hub's refusal.
pub async fn fetch(hub: &Hub) -> Result<Vec<Profile>, Failure> {
    let variables = catalogue_profiles::Variables {};
    Ok(hub
        .run::<CatalogueProfiles>(variables)
        .await?
        .hardware_profiles)
}

impl ProfilesArgs {
    /// Prints a row for each profile and the fixed text of the hub or, with `--json`, the K1
    /// `HardwareProfile` list.
    ///
    /// # Errors
    /// The hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let found = fetch(&invocation.hub()?).await?;
        invocation.output.data(&found, table)?;
        if let Some(first) = found.first() {
            invocation.output.note(&first.notice);
        }
        Ok(())
    }
}

/// The words of a list, or `-` for an empty list.
fn listed(words: &[String]) -> String {
    if words.is_empty() {
        "-".to_owned()
    } else {
        words.join(", ")
    }
}

fn table(found: &Vec<Profile>) -> Table {
    let mut table = Table::new(vec![
        "NAME",
        "VENDOR",
        "PCI VENDOR",
        "FIRMWARE",
        "GRAPHICS PACKAGES",
        "REVIEWED",
    ]);
    for profile in found {
        table.row(vec![
            profile.name.as_str().into(),
            profile.vendor.as_str().into(),
            profile.pci_vendor.as_str().into(),
            listed(&profile.firmware).into(),
            listed(&profile.graphics_packages).into(),
            if profile.reviewed { "yes" } else { "no" }.into(),
        ]);
    }
    table
}
