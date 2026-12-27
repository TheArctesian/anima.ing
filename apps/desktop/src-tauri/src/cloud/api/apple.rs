//! The two calls of `contracts/apple-subscription.md`.

use reqwest::{Client, header::CONTENT_TYPE};
use serde::Deserialize;
use zeroize::Zeroizing;

use super::{CloudError, refusal};

/// The token ties a purchase to the account, so no `Debug`.
#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub enum Answer {
    Off,
    Card,
    Offer {
        product: String,
        token: String,
    },
    Apple {
        until: Option<String>,
        renews: bool,
        failed: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Taken {
    Solo,
    Lapsed,
    OtherAccount,
    Waiting,
    Card,
}

#[derive(Deserialize)]
struct TakenAnswer {
    state: Taken,
}

impl Taken {
    /// The account needs the transaction no more; the others are handed over again.
    pub fn is_final(self) -> bool {
        matches!(self, Self::Solo | Self::Lapsed | Self::OtherAccount)
    }
}

pub async fn solo(http: &Client, base: &str, access: &str) -> Result<Answer, CloudError> {
    let body = post(http, format!("{base}/v1/hub/apple"), access, "{}".into()).await?;
    serde_json::from_slice(&body).map_err(|_| CloudError::Refused)
}

pub async fn purchase(
    http: &Client,
    base: &str,
    access: &str,
    transaction: &str,
) -> Result<Taken, CloudError> {
    let body = serde_json::json!({ "transaction": transaction }).to_string();
    let answer = post(http, format!("{base}/v1/hub/apple/purchase"), access, body).await?;
    serde_json::from_slice::<TakenAnswer>(&answer)
        .map(|taken| taken.state)
        .map_err(|_| CloudError::Refused)
}

async fn post(
    http: &Client,
    address: String,
    access: &str,
    body: String,
) -> Result<Zeroizing<Vec<u8>>, CloudError> {
    let response = http
        .post(address)
        .bearer_auth(access)
        .header(CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await?;
    let status = response.status();
    let body = Zeroizing::new(response.bytes().await?.to_vec());
    if status.is_success() {
        Ok(body)
    } else {
        Err(refusal(status, &body))
    }
}
