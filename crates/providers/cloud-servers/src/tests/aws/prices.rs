use serde_json::json;

use super::{account, fake, images};
use crate::{
    Method,
    tests::fake::{Asked, Fake},
};

pub const API: &str = "https://api.pricing.us-east-1.amazonaws.com/";

/// An answer of the price list with one type.
pub fn products(name: &str, hour: &str) -> String {
    let listed = json!({
        "product": { "attributes": { "instanceType": name, "regionCode": "eu-central-1" } },
        "terms": { "OnDemand": { "A.B": { "priceDimensions": { "A.B.C": {
            "unit": "Hrs", "pricePerUnit": { "USD": hour },
        } } } } },
    });
    json!({ "PriceList": [listed.to_string()] }).to_string()
}

/// The call has the region and the type, and its signature is for the price list.
pub fn asked_for_t3_small(asked: &[Asked]) {
    let price = asked.iter().find(|one| one.url == API).expect("a call");
    assert_eq!(
        price.header("x-amz-target"),
        "AWSPriceListService.GetProducts"
    );
    let signed = price.header("authorization");
    assert!(signed.contains("/us-east-1/pricing/aws4_request"));
    assert!(signed.contains("SignedHeaders=content-type;host;x-amz-date;x-amz-target,"));
    let filters = &price.json()["Filters"];
    assert_eq!(filters[0]["Value"], "t3.small");
    assert_eq!(filters[1]["Value"], "eu-central-1");
}

/// An account with one type and no key.
fn small() -> Fake {
    let kind = "<DescribeInstanceTypesResponse><instanceTypeSet><item><instanceType>t3.small</instanceType>
        <vCpuInfo><defaultVCpus>2</defaultVCpus></vCpuInfo><memoryInfo><sizeInMiB>2048</sizeInMiB></memoryInfo>
        </item></instanceTypeSet></DescribeInstanceTypesResponse>";
    let keys = "<DescribeKeyPairsResponse><keySet/></DescribeKeyPairsResponse>";
    fake(&[(200, kind), (200, &images("")), (200, keys)])
}

#[tokio::test]
async fn cvm_031_the_prices_are_asked_again_after_a_fault() {
    let fake = small().on(Method::Post, API, (503, "")).on(
        Method::Post,
        API,
        (200, &products("t3.small", "0.0240000000")),
    );
    let offer = account(&fake).offer().await.expect("an offer");
    assert_eq!(offer.types[0].prices[0].hourly, Some(0.024));
}

#[tokio::test]
async fn cvm_031_an_account_with_no_permission_for_prices_still_has_its_offer() {
    let denied = r#"{"__type":"AccessDeniedException","Message":"not authorized"}"#;
    let fake = small().on(Method::Post, API, (400, denied));
    let offer = account(&fake).offer().await.expect("an offer");
    assert_eq!(offer.types[0].prices[0].hourly, None);
}
