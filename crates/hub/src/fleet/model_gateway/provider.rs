//! The open way to a provider: an answer whose parts come as they arrive (MGW-006).

use async_trait::async_trait;
use bytes::Bytes;
use futures_util::{StreamExt as _, stream::BoxStream};
use reqwest::header::{CONTENT_ENCODING, CONTENT_TYPE, RETRY_AFTER};

use crate::fleet::cloud_servers::{
    Outbound,
    providers::{Call, Unreachable},
};

pub type Parts = BoxStream<'static, Result<Bytes, Unreachable>>;

/// The start of an answer. When it is dropped, the connection to the provider closes.
pub struct Opened {
    pub status: u16,
    pub content_type: Option<String>,
    /// Whole seconds.
    pub retry_after: Option<u32>,
    pub parts: Parts,
}

/// Sends one request. It follows no redirect and tries no request twice.
#[async_trait]
pub trait Provider: Send + Sync {
    async fn open(&self, call: Call) -> Result<Opened, Unreachable>;
}

#[async_trait]
impl Provider for Outbound {
    async fn open(&self, call: Call) -> Result<Opened, Unreachable> {
        let response = self.request(call).await.ok_or(Unreachable)?;
        let header = |name| response.headers().get(name)?.to_str().ok();
        let codings = response.headers().get_all(CONTENT_ENCODING);
        let plain = codings.iter().all(|coding| coding == "identity");
        Ok(Opened {
            status: response.status().as_u16(),
            // Nobody asked for a compressed answer, and the guard of the key cannot read one.
            content_type: header(CONTENT_TYPE).filter(|_| plain).map(str::to_owned),
            retry_after: header(RETRY_AFTER).and_then(|seconds| seconds.parse().ok()),
            parts: response
                .bytes_stream()
                .map(|part| part.map_err(|_| Unreachable))
                .boxed(),
        })
    }
}
