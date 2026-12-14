use schemars::JsonSchema;
use serde::Deserialize;

use super::documents::{CatalogueList, catalogue_list};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

pub type Entry = catalogue_list::CatalogueListCatalogueEntries;

/// What the list says of an entry with no test on a machine.
pub const NOT_TESTED: &str = "not tested on a machine";

#[derive(Clone, Copy, Debug, clap::ValueEnum, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Tier {
    Tested,
    Generated,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Class {
    Application,
    Shell,
}

#[derive(Debug, Default, clap::Args, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListArgs {
    /// Match part of the recipe ID, name or tag, ignoring case.
    #[arg(long)]
    query: Option<String>,
    /// Show recipes in this tier.
    #[arg(long, value_enum)]
    tier: Option<Tier>,
    /// Show recipes in this class.
    #[arg(long, value_enum)]
    class: Option<Class>,
    /// Require this exact tag, ignoring case.
    #[arg(long)]
    tag: Option<String>,
}

/// Each entry that the hub lists.
///
/// # Errors
/// The hub's refusal.
pub async fn fetch(hub: &Hub, filters: &ListArgs) -> Result<Vec<Entry>, Failure> {
    let variables = catalogue_list::Variables {};
    let mut entries = hub.run::<CatalogueList>(variables).await?.catalogue_entries;
    let query = filters.query.as_deref().unwrap_or("").trim().to_lowercase();
    let tag = filters.tag.as_deref().unwrap_or("").trim().to_lowercase();
    entries.retain(|entry| filters.matches(entry, &query, &tag));
    Ok(entries)
}

impl ListArgs {
    fn matches(&self, entry: &Entry, query: &str, tag: &str) -> bool {
        use catalogue_list::{CatalogueEntryClass, CatalogueTier};
        let tier = self.tier.is_none_or(|tier| {
            matches!(
                (tier, &entry.tier),
                (Tier::Tested, CatalogueTier::TESTED) | (Tier::Generated, CatalogueTier::GENERATED)
            )
        });
        let class = self.class.is_none_or(|class| {
            matches!(
                (class, &entry.class),
                (Class::Application, CatalogueEntryClass::APPLICATION)
                    | (Class::Shell, CatalogueEntryClass::SHELL)
            )
        });
        let search = query.is_empty()
            || entry.id.to_lowercase().contains(query)
            || entry.name.to_lowercase().contains(query)
            || entry
                .tags
                .iter()
                .any(|tag| tag.to_lowercase().contains(query));
        let tagged = tag.is_empty() || entry.tags.iter().any(|value| value.to_lowercase() == tag);
        tier && class && search && tagged
    }

    /// Prints a row for each entry or, with `--json`, the K1 `CatalogueEntry` list.
    ///
    /// # Errors
    /// The hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let found = fetch(&invocation.hub()?, &self).await?;
        invocation.output.data(&found, table)
    }
}

/// `NETWORK_PORT` as `network port`.
pub fn words<T: serde::Serialize>(name: &T) -> String {
    enum_name(name).to_lowercase().replace('_', " ")
}

fn table(found: &Vec<Entry>) -> Table {
    let mut table = Table::new(vec![
        "ID",
        "NAME",
        "KIND",
        "TIER",
        "CLASS",
        "VERSION",
        "MARKS",
        "MACHINE TEST",
        "PINNED",
    ]);
    for entry in found {
        let marks: Vec<String> = entry.marks.iter().map(words).collect();
        let marks = if marks.is_empty() {
            "-".to_owned()
        } else {
            marks.join(", ")
        };
        table.row(vec![
            entry.id.as_str().into(),
            entry.name.as_str().into(),
            words(&entry.kind).as_str().into(),
            words(&entry.tier).as_str().into(),
            words(&entry.class).as_str().into(),
            entry.version.as_str().into(),
            marks.as_str().into(),
            entry
                .last_machine_test
                .as_deref()
                .unwrap_or(NOT_TESTED)
                .into(),
            entry.pinned.as_str().into(),
        ]);
    }
    table
}
