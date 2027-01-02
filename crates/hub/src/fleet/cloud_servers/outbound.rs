//! The requests of the hub to a provider. The host is resolved once and each address must pass the
//! address policy of the hub; an address that no person typed must also be public. The client is
//! bound to those addresses, follows no redirect, uses no proxy and reads at most [`MOST_BYTES`].
//! I/O edge: nothing here logs, and no error holds a header or a body (LOG-007).

mod pin;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use async_trait::async_trait;
use bytes::Bytes;
use chrono::{DateTime, Utc};
use reqwest::{Client, ClientBuilder, Url, header::HeaderValue, redirect::Policy};

use super::providers::{Answer, Call, Caller, Method, Unreachable};
use crate::{
    clock::Clock,
    fleet::targets::{AddressPolicy, public_unicast, resolve_checked},
};

/// A list of the images of a large account is some megabytes.
const MOST_BYTES: usize = 16 * 1024 * 1024;
const TIME_LIMIT: Duration = Duration::from_secs(40);

/// The way out to the providers.
pub struct Outbound {
    policy: AddressPolicy,
    clock: Arc<dyn Clock>,
}

impl Outbound {
    #[must_use]
    pub fn new(policy: AddressPolicy, clock: Arc<dyn Clock>) -> Self {
        Self { policy, clock }
    }

    async fn exchange(&self, call: Call) -> Option<Answer> {
        read(self.request(call).await?).await
    }

    /// The start of the answer, with a body that the caller reads. It has no time limit.
    pub(in crate::fleet) async fn request(&self, call: Call) -> Option<reqwest::Response> {
        let url = Url::parse(&call.url).ok()?;
        if url.scheme() != "https" {
            return None;
        }
        let addresses =
            resolve_checked(url.host_str()?, url.port_or_known_default()?, &self.policy)
                .await
                .ok()?;
        let reachable = |address: &SocketAddr| call.own_address || public_unicast(address.ip());
        if !addresses.iter().all(reachable) {
            return None;
        }
        let client = client(url.domain(), &addresses, call.pinned)?;
        let method = match call.method {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Patch => reqwest::Method::PATCH,
            Method::Delete => reqwest::Method::DELETE,
        };
        let mut request = client.request(method, url);
        for (name, value) in &call.headers {
            let mut value = HeaderValue::from_str(value).ok()?;
            value.set_sensitive(true);
            request = request.header(*name, value);
        }
        if let Some(body) = call.body {
            request = request.body(Bytes::from_owner(body));
        }
        request.send().await.ok()
    }
}

#[async_trait]
impl Caller for Outbound {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
        tokio::time::timeout(TIME_LIMIT, self.exchange(call))
            .await
            .ok()
            .flatten()
            .ok_or(Unreachable)
    }

    fn now(&self) -> DateTime<Utc> {
        self.clock.now()
    }
}

fn client(
    domain: Option<&str>,
    addresses: &[SocketAddr],
    pinned: Option<[u8; 32]>,
) -> Option<Client> {
    let mut builder: ClientBuilder = Client::builder()
        .user_agent("anima-hub")
        .no_proxy()
        .redirect(Policy::none());
    builder = match pinned {
        Some(sha256) => builder.use_preconfigured_tls(pin::only(sha256)?),
        None => builder.use_rustls_tls().tls_built_in_root_certs(true),
    };
    if let Some(domain) = domain {
        builder = builder.resolve_to_addrs(domain, addresses);
    }
    builder.build().ok()
}

async fn read(mut response: reqwest::Response) -> Option<Answer> {
    let status = response.status().as_u16();
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if body.len() + chunk.len() > MOST_BYTES {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    Some(Answer { status, body })
}
