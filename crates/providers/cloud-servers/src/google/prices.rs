//! The prices of on-demand servers, from the Cloud Billing Catalog:
//! `https://cloud.google.com/billing/docs/reference/rest/v1/services.skus/list`. Google sells the
//! cores and the memory of a series apart, by the hour.

use std::collections::HashMap;

use serde::Deserialize;

use super::Api;
use crate::{ProviderError, ServerType};

/// The number of Compute Engine in the catalog.
const LIST: &str = "services/6F81-5844-456A/skus?currencyCode=USD&pageSize=5000&fields=nextPageToken,skus(description,serviceRegions,category/usageType,pricingInfo/pricingExpression(usageUnit,tieredRates))";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Skus {
    #[serde(default)]
    skus: Vec<Sku>,
    next_page_token: Option<String>,
}

impl Skus {
    pub fn next(&self) -> Option<&str> {
        self.next_page_token.as_deref()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sku {
    description: String,
    category: Category,
    #[serde(default)]
    service_regions: Vec<String>,
    #[serde(default)]
    pricing_info: Vec<Pricing>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Category {
    #[serde(default)]
    usage_type: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pricing {
    pricing_expression: Expression,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Expression {
    usage_unit: String,
    #[serde(default)]
    tiered_rates: Vec<Tier>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tier {
    unit_price: Money,
}

#[derive(Deserialize)]
struct Money {
    #[serde(default)]
    units: String,
    #[serde(default)]
    nanos: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    Core,
    Memory,
}

/// The dollars of an hour of one core and of one GB of memory, by the series.
#[derive(Default)]
pub struct Rates(HashMap<(String, Part), f64>);

/// The rates that Google gave. The catalog is a separate API that a project can have turned off, so
/// an account without it has servers and no prices.
pub async fn rates(api: &Api<'_>, region: &str) -> Rates {
    let pages: Result<Vec<Skus>, ProviderError> = api.catalog(LIST).await;
    let skus = pages
        .unwrap_or_default()
        .into_iter()
        .flat_map(|page| page.skus);
    Rates(
        skus.filter(|sku| sku.service_regions.iter().any(|one| one == region))
            .filter_map(|sku| rate(&sku))
            .collect(),
    )
}

/// `None` for anything that is not a core or the memory of an on-demand server.
fn rate(sku: &Sku) -> Option<((String, Part), f64)> {
    if sku.category.usage_type != "OnDemand" {
        return None;
    }
    let (what, _) = sku.description.split_once(" running in ")?;
    let (series, part, unit) = match what.strip_suffix(" Instance Core") {
        Some(series) => (series, Part::Core, "h"),
        None => (what.strip_suffix(" Instance Ram")?, Part::Memory, "GiBy.h"),
    };
    let series = series.strip_suffix(" AMD").unwrap_or(series);
    let expression = &sku.pricing_info.first()?.pricing_expression;
    let [tier] = expression.tiered_rates.as_slice() else {
        return None;
    };
    let price = tier.unit_price.units.parse::<f64>().unwrap_or(0.0) + tier.unit_price.nanos / 1e9;
    (expression.usage_unit == unit && price > 0.0)
        .then(|| ((series.to_ascii_lowercase(), part), price))
}

impl Rates {
    pub fn hourly(&self, of: &ServerType) -> Option<f64> {
        let series = of.id.split('-').next()?.to_owned();
        let core = self.0.get(&(series.clone(), Part::Core))?;
        let memory = self.0.get(&(series, Part::Memory))?;
        // The three shared types show 2 cores and bill a part of them.
        let cores = match of.id.as_str() {
            "e2-micro" => 0.25,
            "e2-small" => 0.5,
            "e2-medium" => 1.0,
            _ => f64::from(of.cores),
        };
        Some(cores * core + f64::from(of.memory_mb) / 1024.0 * memory)
    }
}
