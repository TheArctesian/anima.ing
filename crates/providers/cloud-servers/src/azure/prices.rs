//! The prices of on-demand Linux servers, from the public price list:
//! `https://learn.microsoft.com/rest/api/cost-management/retail-prices/azure-retail-prices`.

use std::collections::HashMap;

use serde::Deserialize;

use crate::{
    Call, Caller, Method, ProviderError,
    rest::{decoded, escaped},
};

const LIST: &str = "https://prices.azure.com/api/retail/prices";
const PAGE: usize = 1000;
/// More pages than one kind of size has in a region.
const MOST_PAGES: usize = 6;

#[derive(Deserialize)]
struct Prices {
    #[serde(rename = "Items", default)]
    items: Vec<Listed>,
    #[serde(rename = "NextPageLink")]
    next: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    #[serde(default)]
    arm_sku_name: String,
    product_name: String,
    meter_name: String,
    unit_of_measure: String,
    retail_price: f64,
}

/// The dollars of an hour of each size that starts with one of `starts`. The list needs no
/// account. When it does not answer, the servers have no prices.
pub async fn hourly(caller: &dyn Caller, region: &str, starts: &[&str]) -> HashMap<String, f64> {
    let mut prices = HashMap::new();
    for start in starts {
        if read(caller, (region, start), &mut prices).await.is_err() {
            break;
        }
    }
    prices
}

async fn read(
    caller: &dyn Caller,
    (region, start): (&str, &str),
    prices: &mut HashMap<String, f64>,
) -> Result<(), ProviderError> {
    let filter = escaped(&format!(
        "serviceName eq 'Virtual Machines' and priceType eq 'Consumption' and armRegionName eq '{region}' and startswith(productName, 'Virtual Machines') and startswith(armSkuName, '{start}')"
    ));
    for page in 0..MOST_PAGES {
        let url = format!("{LIST}?$filter={filter}&$skip={}", page * PAGE);
        let answer = caller.send(Call::new(Method::Get, url)).await;
        let answer = answer.map_err(|_| ProviderError::Unavailable)?;
        if answer.status != 200 {
            return Err(ProviderError::of(answer.status, None));
        }
        let found: Prices = decoded(&answer)?;
        prices.extend((found.items.into_iter()).filter_map(price));
        if found.next.is_none_or(|next| next.is_empty()) {
            break;
        }
    }
    Ok(())
}

/// `None` for Windows and for a server that Azure can take back.
fn price(listed: Listed) -> Option<(String, f64)> {
    let other = listed.product_name.contains("Windows")
        || listed.meter_name.contains("Spot")
        || listed.meter_name.contains("Low Priority");
    let counts = !other && listed.unit_of_measure == "1 Hour" && listed.retail_price > 0.0;
    counts.then_some((listed.arm_sku_name, listed.retail_price))
}
