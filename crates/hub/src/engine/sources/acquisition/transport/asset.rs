//! The fetch of an asset of a source, such as the custom social preview of a repository (K-E1
//! Section 1a, R-NEW-socialpreview). The address can hold a token of a private repository, so
//! it never reaches a log, an error, an audit entry or an event (LOG-007).

use std::net::IpAddr;

use reqwest::{
    Client, Url,
    header::{ACCEPT, HeaderValue},
    redirect::Policy,
};
use source_exchange::{Declaration, Method, Request, Target};

use super::{Answer, CONNECT_TIMEOUT, Fault, TIMEOUT, Transport, read_capped};
use crate::fleet::targets::{TargetError, resolve_checked};

/// The most bytes of an asset the hub reads; past it the provider gets `Body::TooLarge`.
const ASSET_CAP: usize = 1024 * 1024;
const IMAGES: &str = "image/png, image/jpeg, image/gif, image/webp";

/// `url` when it is `https` on a host that `declaration` lists, by name, on the default port,
/// with no user or password.
fn declared(declaration: &Declaration, url: &str) -> Option<Url> {
    let url = Url::parse(url).ok()?;
    let plain = url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none();
    let host = url.domain()?;
    let listed = declaration.asset_hosts.contains(&host);
    (plain && listed).then_some(url)
}

impl Transport {
    /// A tests' transport sends the asset to its loopback stub, with the same path and query.
    fn asset_address(&self, mut url: Url) -> Result<Url, Fault> {
        let Some(stub) = &self.base_override else {
            return Ok(url);
        };
        url.set_scheme(stub.scheme()).map_err(|()| Fault::Refused)?;
        url.set_host(stub.host_str()).map_err(|_| Fault::Refused)?;
        url.set_port(stub.port()).map_err(|()| Fault::Refused)?;
        Ok(url)
    }

    /// A `GET` with no `Authorization` header and no header of the source. The host is resolved
    /// one time, each address passes the hub's address policy, and the connection goes only to
    /// a checked address; no redirect is followed.
    ///
    /// # Errors
    /// [`Fault::Refused`] when the request is not an asset on a declared host, or an address of
    /// the host is refused: nothing is sent. [`Fault::Network`] when the host does not resolve
    /// or answer.
    pub(in crate::engine::sources) async fn asset(
        &self,
        declaration: &Declaration,
        request: &Request,
    ) -> Result<Answer, Fault> {
        let Method::Get = request.method;
        let Target::Asset { url } = &request.target else {
            return Err(Fault::Refused);
        };
        let url = declared(declaration, url).ok_or(Fault::Refused)?;
        let url = self.asset_address(url)?;
        let host = url.host_str().ok_or(Fault::Refused)?.to_owned();
        let port = url.port_or_known_default().ok_or(Fault::Refused)?;
        let addresses = resolve_checked(&host, port, &self.policy)
            .await
            .map_err(|error| match error {
                TargetError::Refused => Fault::Refused,
                TargetError::Unresolved => Fault::Network,
            })?;
        let mut client = Client::builder()
            .use_rustls_tls()
            .user_agent("anima-hub")
            .no_proxy()
            .redirect(Policy::none())
            .https_only(self.base_override.is_none())
            .timeout(TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT);
        if host.parse::<IpAddr>().is_err() {
            client = client.resolve_to_addrs(&host, &addresses);
        }
        let client = client.build().map_err(|_| Fault::Network)?;
        let sent = client
            .get(url)
            .header(ACCEPT, HeaderValue::from_static(IMAGES));
        let response = sent.send().await.map_err(|_| Fault::Network)?;
        read_capped(response, ASSET_CAP).await
    }
}

#[cfg(test)]
mod tests {
    use super::declared;

    #[test]
    fn r_socialpreview_the_transport_checks_the_host_of_an_asset_again() {
        let github = provider_github::DECLARATION;
        let image = "https://repository-images.githubusercontent.com/1/a?token=x";
        assert!(declared(&github, image).is_some());
        for refused in [
            "http://repository-images.githubusercontent.com/1/a",
            "https://user:pass@repository-images.githubusercontent.com/1/a",
            "https://repository-images.githubusercontent.com:8443/1/a",
            "https://api.github.com/app/installations",
            "https://127.0.0.1/1/a",
            "https://[::1]/1/a",
            "not an address",
        ] {
            assert!(declared(&github, refused).is_none(), "{refused}");
        }
        assert!(
            declared(&provider_dawarich::DECLARATION, image).is_none(),
            "a source with no asset host fetches no asset"
        );
    }
}
