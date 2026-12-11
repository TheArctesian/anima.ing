//! One HTTPS request of the certificates (Section 12.5): to the ACME authority or to the API of
//! the DNS zone, which are on the public internet. The host is resolved once; each address must
//! pass the address policy of the hub and be a public address ([`public`]: no private, shared,
//! VPN, loopback, link-local or reserved range, SF-NEW-h22egresspolicy). The client is pinned to
//! those addresses, resolves nothing else, follows no redirect, uses no proxy and reads at most
//! [`BODY_CAP`] bytes, all within one deadline. I/O edge; nothing here logs, and no error holds a
//! header, a body or the address (LOG-007).

use std::{
    error::Error,
    future,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    sync::Arc,
    time::Duration,
};

use reqwest::{
    Certificate, Client, Method, Url,
    dns::{Name, Resolve, Resolving},
    header::HeaderMap,
    redirect::Policy,
};
use tokio::time::{Instant, timeout_at};

use crate::fleet::targets::{AddressPolicy, resolve_checked};

/// The most bytes of one answer; a certificate chain of Let's Encrypt is about 4 KiB.
pub(super) const BODY_CAP: usize = 64 * 1024;
/// The longest one request may take, from the lookup to the last byte.
const TIME_LIMIT: Duration = Duration::from_secs(30);

/// Why a request got no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(super) enum EgressError {
    #[error("the address is not an https address with a host")]
    Url,
    #[error("the host does not resolve to an address the hub may reach")]
    Target,
    #[error("the client cannot be made")]
    Setup,
    #[error("the connection failed")]
    Connection,
    #[error("the answer is larger than the limit")]
    TooLarge,
    #[error("no answer in time")]
    TimedOut,
}

/// One request. No `Debug`: a header can hold a token (LOG-007).
pub(super) struct Request {
    pub method: Method,
    pub url: Url,
    pub headers: HeaderMap,
    pub body: Option<Vec<u8>>,
}

/// One answer, with a body of at most [`BODY_CAP`] bytes.
pub(super) struct Reply {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

/// The outbound path of the certificates.
#[derive(Clone)]
pub(super) struct Egress {
    policy: AddressPolicy,
    extra_roots: Vec<Vec<u8>>,
}

#[derive(Debug, thiserror::Error)]
#[error("the client of the certificates resolves no names")]
struct LookupRefused;

struct NoLookup;

impl Resolve for NoLookup {
    fn resolve(&self, _name: Name) -> Resolving {
        Box::pin(future::ready(Err(
            Box::new(LookupRefused) as Box<dyn Error + Send + Sync>
        )))
    }
}

impl Egress {
    pub(super) const fn new(policy: AddressPolicy) -> Self {
        Self {
            policy,
            extra_roots: Vec::new(),
        }
    }

    /// Trusts one more root, for a test server on this computer.
    #[cfg(test)]
    pub(super) fn trusting(mut self, der: Vec<u8>) -> Self {
        self.extra_roots.push(der);
        self
    }

    /// Sends `request` and reads its answer within one deadline.
    ///
    /// # Errors
    /// [`EgressError`] of the step that failed; `TooLarge` for a body over [`BODY_CAP`].
    pub(super) async fn send(&self, request: Request) -> Result<Reply, EgressError> {
        let deadline = Instant::now() + TIME_LIMIT;
        timeout_at(deadline, self.exchange(request))
            .await
            .map_err(|_| EgressError::TimedOut)?
    }

    async fn exchange(&self, request: Request) -> Result<Reply, EgressError> {
        let Request {
            method,
            url,
            mut headers,
            body,
        } = request;
        if url.scheme() != "https" {
            return Err(EgressError::Url);
        }
        let host = url.host_str().ok_or(EgressError::Url)?;
        let port = url.port_or_known_default().ok_or(EgressError::Url)?;
        let addresses = resolve_checked(host, port, &self.policy)
            .await
            .map_err(|_| EgressError::Target)?;
        if !addresses.iter().all(|address| self.reachable(address.ip())) {
            return Err(EgressError::Target);
        }
        let client = self.pinned_client(url.domain(), &addresses)?;
        for value in headers.values_mut() {
            value.set_sensitive(true);
        }
        let mut builder = client.request(method, url).headers(headers);
        if let Some(body) = body {
            builder = builder.body(body);
        }
        let mut response = builder.send().await.map_err(|_| EgressError::Connection)?;
        if response
            .content_length()
            .is_some_and(|length| length > BODY_CAP as u64)
        {
            return Err(EgressError::TooLarge);
        }
        let mut read = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| EgressError::Connection)?
        {
            if read.len() + chunk.len() > BODY_CAP {
                return Err(EgressError::TooLarge);
            }
            read.extend_from_slice(&chunk);
        }
        Ok(Reply {
            status: response.status().as_u16(),
            headers: response.headers().clone(),
            body: read,
        })
    }

    /// A public address; a loopback address only when the policy permits it, which only the
    /// policy of a test does.
    fn reachable(&self, ip: IpAddr) -> bool {
        public(ip) || (ip.is_loopback() && self.policy.permits(ip))
    }

    fn pinned_client(
        &self,
        domain: Option<&str>,
        addresses: &[std::net::SocketAddr],
    ) -> Result<Client, EgressError> {
        let mut builder = Client::builder()
            .use_rustls_tls()
            .tls_built_in_root_certs(true)
            .user_agent("anima-hub")
            .no_proxy()
            .redirect(Policy::none())
            .dns_resolver(Arc::new(NoLookup));
        if let Some(domain) = domain {
            builder = builder.resolve_to_addrs(domain, addresses);
        }
        for der in &self.extra_roots {
            let root = Certificate::from_der(der).map_err(|_| EgressError::Setup)?;
            builder = builder.add_root_certificate(root);
        }
        builder.build().map_err(|_| EgressError::Setup)
    }
}

/// Whether `ip` is a public unicast address: not in a private, shared (`100.64.0.0/10`, also the
/// VPN), loopback, link-local, documentation, benchmark, multicast or reserved range.
#[must_use]
pub(super) fn public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => public_v4(v4),
        IpAddr::V6(v6) => public_v6(v6),
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    let reserved = a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (18..20).contains(&b));
    !(reserved
        || ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_documentation()
        || ip.is_broadcast())
}

fn public_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    let unique_local = first & 0xfe00 == 0xfc00;
    let link_local = first & 0xffc0 == 0xfe80;
    let documentation = first == 0x2001 && ip.segments()[1] == 0x0db8;
    let global_unicast = first & 0xe000 == 0x2000;
    global_unicast && !(unique_local || link_local || documentation)
}
