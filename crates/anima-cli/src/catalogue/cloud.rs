//! `anima catalogue cloud` and `anima_catalogue_cloud` (HOST-061, task H195): the cloud places of
//! one entry. It reads the hub and the Anima.ing account, and orders nothing.

mod places;

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

pub use places::{Licence, Needs, Places, place};

use super::documents::catalogue_show::CatalogueGpu;
use super::show::{self, Entry};
use crate::billing::{self, account::Account};
use crate::failure::Failure;
use crate::hub::{Hub, cloud::CloudError};
use crate::invocation::Invocation;
use crate::mcp::{
    arguments::parse,
    catalogue::Access,
    definition::{Definition, Effect},
    outcome::ToolError,
};
use crate::output::Table;

#[derive(Debug, clap::Args, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CloudArgs {
    /// The identifier of the entry, as `anima catalogue list` shows it.
    id: String,
}

fn needs_of(entry: &Entry) -> Option<Needs> {
    entry.needs.as_ref().map(|needs| Needs {
        memory_mib: u32::try_from(needs.memory_mib).unwrap_or(u32::MAX),
        disk_gib: needs
            .disk_gib
            .map(|gib| u32::try_from(gib).unwrap_or(u32::MAX)),
        gpu: matches!(needs.gpu, CatalogueGpu::REQUIRED),
    })
}

fn licence_of(entry: &Entry) -> Licence {
    match &entry.paid_hosting {
        Some(hosting) if hosting.allowed => Licence::PaidHostingAllowed,
        Some(_) => Licence::PaidHostingNotAllowed,
        None => Licence::NotRead,
    }
}

impl CloudArgs {
    /// Prints the places in the order of R-912, each offer that is left out with its reason, and
    /// why no order is possible.
    ///
    /// # Errors
    /// [`Failure`] with no sign-in of the account, for an entry that is not listed, or the
    /// refusal of the hub or of the account service.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let account = billing::account_of(invocation);
        let places = self.read(&invocation.hub()?, &account).await?;
        invocation.output.data(&places, table)
    }

    /// The sign-in is checked first, so that a person with none gets its fix before the hub is
    /// asked.
    async fn read(&self, hub: &Hub, account: &Account) -> Result<Places, Failure> {
        if !account.signed_in().map_err(billing::failure)? {
            return Err(billing::failure(CloudError::SignedOut.into()));
        }
        let entry = show::fetch(hub, &self.id).await?;
        let needs = needs_of(&entry);
        let filters = needs.unwrap_or_default();
        let memory = (filters.memory_mib > 0).then_some(filters.memory_mib);
        let page = crate::cloud::application_offers(account, memory, filters.disk_gib, filters.gpu)
            .await?;
        Ok(place(&entry.id, needs, licence_of(&entry), &page))
    }
}

fn price(offer: &places::Offer) -> String {
    offer.monthly_usd_cents.map_or_else(
        || "Price unknown".to_owned(),
        |cents| format!("USD {}.{:02}/month estimated", cents / 100, cents % 100),
    )
}

const fn group(model: &str) -> &'static str {
    match model.as_bytes() {
        b"owned" => "Your hardware",
        b"byoc" => "Connected cloud",
        _ => "Anima Cloud",
    }
}

fn table(places: &Places) -> Table {
    let mut table = Table::record();
    table.pair("Entry", places.entry.as_str());
    table.pair("Availability", places.availability.as_str());
    for offer in &places.places {
        let shape = format!(
            "{} · {} · {} · {} CPU · {} MiB · {} GiB · {}",
            group(&offer.model),
            offer.region,
            offer.arch,
            offer.cpu,
            offer.memory_mib,
            offer.disk_gib,
            price(offer)
        );
        table.pair(offer.id.as_str(), shape);
    }
    for out in &places.left_out {
        table.pair(
            out.id.as_str(),
            format!("{}: left out. {}", group(&out.model), out.reason),
        );
    }
    table.pair("Order", places.order_reason);
    table
}

/// The MCP tool `anima_catalogue_cloud`, in the cloud tool set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloudPlacesTool;

impl CloudPlacesTool {
    #[must_use]
    pub fn definition(self) -> Definition {
        Definition::new::<CloudArgs>(
            "anima_catalogue_cloud",
            Access::Read,
            Effect::Reads,
            "The cloud places of one catalogue entry, for an entry that no machine of the hub \
             can run: your hardware, then a connected cloud account, then Anima Cloud. Anima \
             Cloud only when the licence of the application allows paid hosting. It orders \
             nothing. Requires anima billing login and explicit selection of the cloud toolset.",
        )
        .returns(&[
            ("entry", "string", "The identifier of the entry."),
            ("availability", "string", "The reason of account discovery."),
            (
                "places",
                "array",
                "Offers that can take the entry, in order.",
            ),
            (
                "left_out",
                "array",
                "Offers that cannot, each with its reason.",
            ),
            ("can_order", "boolean", "Always false."),
            ("order_reason", "string", "Why no order is possible."),
        ])
        .returns_nullable(
            "needs",
            "object",
            "The needs of the entry; null when nobody read them.",
        )
        .returns_nullable("revision", "string", "Inventory revision.")
    }

    /// # Errors
    /// Refuses wrong arguments and a missing sign-in before it asks the hub.
    pub async fn call(
        self,
        hub: &Hub,
        account: Option<&Account>,
        arguments: Option<JsonObject>,
    ) -> Result<Value, ToolError> {
        let args: CloudArgs = parse(arguments)?;
        let account = account.ok_or_else(|| billing::failure(CloudError::SignedOut.into()))?;
        let places = args.read(hub, account).await;
        Ok(json!(places.map_err(crate::cloud::for_agent)?))
    }
}
