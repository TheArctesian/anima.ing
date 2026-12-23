//! The prices of on-demand Linux servers, from the Price List Query API:
//! `https://docs.aws.amazon.com/aws-cost-management/latest/APIReference/API_pricing_GetProducts.html`.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};

use super::query::{Ec2, Endpoint};
use crate::ProviderError;

/// The one endpoint has the prices of every region.
const REGION: &str = "us-east-1";
const JSON: &str = "application/x-amz-json-1.1";
/// The longest value of a filter.
const LONGEST_VALUE: usize = 1024;
/// More pages than one filter value has: a page has 100 prices.
const MOST_PAGES: u32 = 5;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Products {
    /// Each one is a JSON document in a string.
    #[serde(default)]
    price_list: Vec<String>,
    next_token: Option<String>,
}

#[derive(Deserialize)]
struct Listed {
    product: Product,
    terms: Terms,
}

#[derive(Deserialize)]
struct Product {
    attributes: Attributes,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Attributes {
    instance_type: String,
}

#[derive(Deserialize)]
struct Terms {
    #[serde(rename = "OnDemand", default)]
    on_demand: HashMap<String, Term>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Term {
    price_dimensions: HashMap<String, Dimension>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Dimension {
    unit: String,
    price_per_unit: HashMap<String, String>,
}

/// The dollars of an hour of each of `types` whose price AWS gave. The permission for the price
/// list is a separate one, so an account without it has servers and no prices.
pub async fn hourly(ec2: &Ec2<'_>, types: &[&str]) -> HashMap<String, f64> {
    let mut prices = HashMap::new();
    for names in values(types) {
        if read(ec2, &names, &mut prices).await.is_err() {
            break;
        }
    }
    prices
}

/// The types as few filter values, each with commas and not too long.
fn values(types: &[&str]) -> Vec<String> {
    types.iter().fold(Vec::new(), |mut values, name| {
        match values.last_mut() {
            Some(last) if last.len() + 1 + name.len() <= LONGEST_VALUE => {
                last.push(',');
                last.push_str(name);
            }
            _ => values.push((*name).to_owned()),
        }
        values
    })
}

async fn read(
    ec2: &Ec2<'_>,
    names: &str,
    prices: &mut HashMap<String, f64>,
) -> Result<(), ProviderError> {
    let endpoint = Endpoint {
        host: format!("api.pricing.{REGION}.amazonaws.com"),
        region: REGION,
        service: "pricing",
        content_type: JSON,
        target: Some("AWSPriceListService.GetProducts"),
    };
    let mut next = None;
    for _ in 0..MOST_PAGES {
        let body = question(ec2.region(), names, next.as_deref()).to_string();
        let answer = ec2.post(&endpoint, body.as_bytes()).await?;
        let page: Products =
            serde_json::from_slice(&answer.body).map_err(|_| ProviderError::Unexpected)?;
        prices.extend(page.price_list.iter().filter_map(|text| price(text)));
        next = page.next_token.filter(|token| !token.is_empty());
        if next.is_none() {
            break;
        }
    }
    Ok(())
}

fn question(region: &str, names: &str, next: Option<&str>) -> Value {
    let filter = |kind: &str, field: &str, value: &str| json!({ "Type": kind, "Field": field, "Value": value });
    let mut question = json!({
        "ServiceCode": "AmazonEC2", "FormatVersion": "aws_v1", "MaxResults": 100,
        "Filters": [
            filter("ANY_OF", "instanceType", names),
            filter("TERM_MATCH", "regionCode", region),
            filter("TERM_MATCH", "operatingSystem", "Linux"),
            filter("TERM_MATCH", "preInstalledSw", "NA"),
            filter("TERM_MATCH", "tenancy", "Shared"),
            filter("TERM_MATCH", "capacitystatus", "Used"),
        ],
    });
    if let Some(token) = next {
        question["NextToken"] = json!(token);
    }
    question
}

/// `None` for a text that is not the price of an hour in dollars.
fn price(text: &str) -> Option<(String, f64)> {
    let listed: Listed = serde_json::from_str(text).ok()?;
    let hour = (listed.terms.on_demand.values())
        .flat_map(|term| term.price_dimensions.values())
        .filter(|one| one.unit == "Hrs")
        .find_map(|one| one.price_per_unit.get("USD")?.parse::<f64>().ok())?;
    (hour.is_finite() && hour > 0.0).then_some((listed.product.attributes.instance_type, hour))
}
