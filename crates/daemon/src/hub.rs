//! The daemon's one HTTP client and its calls to the hub (K8 Section 1; K-E5 Section 2.1).
//!
//! In the link mode the client sends plain HTTP on the Unix socket of `anima-link`, and to no
//! TCP port (R-172). It writes a request only to a connection whose peer passed its check
//! ([`peer`]).
//!
//! The client verifies certificates against the web PKI roots, follows no redirect, ignores
//! proxy variables, keeps no cookie, and gives up after 10 seconds (MET-020). It logs nothing:
//! its callers log at their own boundary, and never a code, a token or a body (LOG-007).

pub mod answer;
#[cfg(target_os = "linux")]
mod artifact;
pub mod body;
#[path = "hub/exchange/directory.rs"]
mod directory;
pub mod enrolment;
mod exchange;
#[cfg(target_os = "linux")]
pub(crate) mod handoffs;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) mod link_identity;
pub mod link_socket;
mod managed_code;
#[cfg(unix)]
pub mod peer;
pub mod remote_code;
mod sessions;
#[cfg(unix)]
mod sign_ins;
mod turns;
#[cfg(unix)]
mod unix;
#[cfg(target_os = "linux")]
pub mod update;
#[cfg(windows)]
mod windows;
pub mod work;
mod workspaces;

use std::path::Path;
use std::time::Duration;

use daemon_core::wire::{
    Batch, DaemonToken, DeviceKeyRequest, DeviceKeyState, EnrolRequest, Enrolled, EnrolmentCode,
    FetchedKey, KeyFetch, KeyOffer, PushAccepted, RenewRequest, Renewed, ThreadUpload,
    ThreadUploadReceipt, VncReport,
};
use reqwest::{Client, Url, redirect};
use zeroize::Zeroizing;

use crate::config::origin::Reach;
use answer::{Answer, Cause};
use exchange::observe_date;
use link_socket::LinkSocketError;
#[cfg(unix)]
use peer::{Expected, PeerError};
#[cfg(unix)]
use unix::Local;
#[cfg(windows)]
use windows::Local;

/// How long one request may take, connection and answer together (K8 Section 7).
pub const TIMEOUT: Duration = Duration::from_secs(10);

/// The base URL of a client for the socket of the link. No request goes to this address: the
/// client connects to the socket and sets the loopback `Host` itself.
const ON_LINK_SOCKET: &str = "http://127.0.0.1/";

#[derive(Debug, thiserror::Error)]
pub enum HubError {
    #[error("the HTTP client could not be built")]
    Build,
    #[error(transparent)]
    LinkSocket(#[from] LinkSocketError),
    #[cfg(unix)]
    #[error(transparent)]
    Peer(#[from] PeerError),
}

/// One request: its route, its bearer (none for enrolment), its JSON body and the statuses that
/// mean success. A push takes `204`, and `200` with `Accepted` (K8 Section 8.2).
struct Call<'a> {
    route: &'static str,
    bearer: Option<&'a DaemonToken>,
    body: Zeroizing<Vec<u8>>,
    ok: &'static [u16],
    response_limit: usize,
}

/// A client for one hub.
pub struct HubClient {
    http: Client,
    base: Url,
    timeout: Duration,
    local: Option<Local>,
}

impl HubClient {
    #[cfg(target_os = "linux")]
    pub(crate) fn bound_link(&self, identity: link_identity::LinkIdentity) -> Option<Self> {
        let local = self.local.as_ref()?.bound(identity);
        Some(Self {
            http: self.http.clone(),
            base: self.base.clone(),
            timeout: self.timeout,
            local: Some(local),
        })
    }

    /// A client for the hub at `base` that gives up on a request after `limit`, connection and
    /// answer together (callers pass [`TIMEOUT`]). Pass an [`Origin`](crate::config::origin::Origin)'s
    /// URL; the rule for what a hub origin is belongs to the origin's parser.
    ///
    /// # Errors
    /// [`HubError`] when the TLS roots cannot be set up.
    pub fn new(base: Url, limit: Duration) -> Result<Self, HubError> {
        let http = Client::builder()
            .redirect(redirect::Policy::none())
            .no_proxy()
            .timeout(limit);
        #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
        let http = if let Some(pem) = crate::linux_role::hub_ca(&base) {
            let certificate = reqwest::Certificate::from_pem(pem).map_err(|_| HubError::Build)?;
            http.tls_built_in_root_certs(false)
                .add_root_certificate(certificate)
        } else {
            http
        };
        let http = http.build().map_err(|_| HubError::Build)?;
        Ok(Self {
            http,
            base,
            timeout: limit,
            local: None,
        })
    }

    /// A client for the hub behind the socket of `anima-link` at `socket` (K8 Section 1). Each
    /// request goes to the socket and to nothing else; on Linux it can go on a connection that
    /// the hub keeps alive. On Unix it goes only to the peer that this daemon expects
    /// ([`Expected::of_this_daemon`]), checked again before each request; Windows checks the
    /// access list of the socket.
    ///
    /// # Errors
    /// [`HubError::LinkSocket`] when a different user could listen at the path;
    /// [`HubError::Peer`] when the user or the signature of this daemon cannot be read.
    pub fn over_link(socket: &Path, limit: Duration) -> Result<Self, HubError> {
        #[cfg(unix)]
        return Self::over_link_to(socket, limit, Expected::of_this_daemon()?);
        #[cfg(windows)]
        {
            link_socket::trusted(socket)?;
            let mut client = Self::on_link_socket(limit)?;
            client.local = Some(Local::new(socket.to_path_buf(), limit));
            Ok(client)
        }
    }

    /// As [`HubClient::over_link`], with the peer that a request may go to given as `expected`.
    ///
    /// # Errors
    /// [`HubError::LinkSocket`] when a different user could listen at the path.
    #[cfg(unix)]
    pub fn over_link_to(
        socket: &Path,
        limit: Duration,
        expected: Expected,
    ) -> Result<Self, HubError> {
        link_socket::trusted(socket)?;
        let mut client = Self::on_link_socket(limit)?;
        client.local = Some(Local::new(socket.to_path_buf(), limit, expected));
        Ok(client)
    }

    /// The private worker connects only to the desktop UID recorded by root.
    #[cfg(target_os = "linux")]
    pub(crate) fn hosting_link(socket: &Path, user: u32) -> Result<Self, HubError> {
        let mut client = Self::on_link_socket(TIMEOUT)?;
        let peer = Expected {
            user,
            program: peer::Program::OfTheUser,
        };
        client.local = Some(Local::new(socket.to_path_buf(), TIMEOUT, peer));
        Ok(client)
    }

    #[cfg(target_os = "linux")]
    pub(crate) async fn hosting_stream(&self) -> Option<tokio::net::UnixStream> {
        self.local.as_ref()?.connect().await.ok()
    }

    fn on_link_socket(limit: Duration) -> Result<Self, HubError> {
        Self::new(
            Url::parse(ON_LINK_SOCKET).map_err(|_| HubError::Build)?,
            limit,
        )
    }

    /// A client for the hub that `reach` names; `own_socket` is the socket in the daemon's own
    /// folder, for a daemon that was enrolled with an old link origin.
    ///
    /// # Errors
    /// [`HubError`] as [`HubClient::new`] and [`HubClient::over_link`].
    pub fn reaching(
        reach: Reach<'_>,
        own_socket: &Path,
        limit: Duration,
    ) -> Result<Self, HubError> {
        match reach {
            Reach::Https(url) => Self::new(url.clone(), limit),
            Reach::LinkSocket(socket) => Self::over_link(socket, limit),
            Reach::OwnLinkSocket => Self::over_link(own_socket, limit),
        }
    }

    /// `POST /daemon/v1/enrol` (K8 Sections 3 and 12), with the key of the device when it has
    /// one. The code is spent by this call.
    pub async fn enrol(&self, code: EnrolmentCode, key: Option<KeyOffer>) -> Answer<Enrolled> {
        let call = Call {
            route: "daemon/v1/enrol",
            bearer: None,
            body: json(&EnrolRequest { code, key }),
            response_limit: body::LIMIT,
            ok: &[200],
        };
        self.post(call, |_, body| read_json(body)).await
    }

    /// `POST /daemon/v1/push` (K8 Section 4): `None` for `204`, the `Accepted` of a `200`.
    pub async fn push(&self, token: &DaemonToken, batch: &Batch) -> Answer<Option<PushAccepted>> {
        let call = Call {
            route: "daemon/v1/push",
            bearer: Some(token),
            body: json(batch),
            response_limit: body::LIMIT,
            ok: &[204, 200],
        };
        // An `Accepted` that does not read is ignored; the batch is stored either way.
        self.post(call, |status, body| {
            Some((status == 200).then(|| read_json(body)).flatten())
        })
        .await
    }

    /// Publishes a bounded transcript batch (K8 Section 4.2).
    pub async fn upload_thread(
        &self,
        token: &DaemonToken,
        upload: &ThreadUpload,
    ) -> Answer<ThreadUploadReceipt> {
        let call = Call {
            route: "daemon/v1/threads/entries",
            bearer: Some(token),
            body: json(upload),
            response_limit: body::LIMIT,
            ok: &[200],
        };
        self.post(call, |_, body| read_json(body)).await
    }

    /// `POST /daemon/v1/keys/fetch` (K-E5 Section 2.1).
    pub async fn fetch_key(&self, token: &DaemonToken, asked: &KeyFetch) -> Answer<FetchedKey> {
        let call = Call {
            route: "daemon/v1/keys/fetch",
            bearer: Some(token),
            body: json(asked),
            response_limit: body::LIMIT,
            ok: &[200],
        };
        self.post(call, |_, body| read_json(body)).await
    }

    /// `POST /daemon/v1/screen-sharing/vnc` (K8 Section 11): `204` when the hub took the report.
    pub async fn report_vnc(&self, token: &DaemonToken, report: &VncReport) -> Answer<()> {
        let call = Call {
            route: "daemon/v1/screen-sharing/vnc",
            bearer: Some(token),
            body: json(report),
            response_limit: body::LIMIT,
            ok: &[204],
        };
        self.post(call, |_, _| Some(())).await
    }

    /// `POST /daemon/v1/renew` with the current token and the next key (K8 Sections 5 and 12).
    pub async fn renew(&self, token: &DaemonToken, key: Option<KeyOffer>) -> Answer<Renewed> {
        let call = Call {
            route: "daemon/v1/renew",
            bearer: Some(token),
            body: json(&RenewRequest { key }),
            response_limit: body::LIMIT,
            ok: &[200],
        };
        self.post(call, |_, body| read_json(body)).await
    }

    /// `POST /daemon/v1/device-key` (K8 Section 12): a key of a device that has none at the hub.
    pub async fn offer_key(
        &self,
        token: &DaemonToken,
        asked: &DeviceKeyRequest,
    ) -> Answer<DeviceKeyState> {
        let call = Call {
            route: "daemon/v1/device-key",
            bearer: Some(token),
            body: json(asked),
            response_limit: body::LIMIT,
            ok: &[200],
        };
        self.post(call, |_, body| read_json(body)).await
    }
}

/// Whether the program at the socket of the link at `socket` is a peer that `expected` admits.
/// Nothing is written to it. False when nothing listens there or the check takes longer than
/// [`TIMEOUT`].
///
/// # Errors
/// [`HubError::LinkSocket`] when a different user could listen at the path.
#[cfg(unix)]
pub(crate) async fn link_admits(socket: &Path, expected: &Expected) -> Result<bool, HubError> {
    link_socket::trusted(socket)?;
    let checking = unix::checked(socket, expected);
    Ok(matches!(
        tokio::time::timeout(TIMEOUT, checking).await,
        Ok(Ok(_))
    ))
}

fn cause(error: &reqwest::Error) -> Cause {
    if error.is_timeout() {
        Cause::Timeout
    } else {
        Cause::Network
    }
}

fn json(value: &impl serde::Serialize) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(serde_json::to_vec(value).expect("a K8 request body serialises"))
}

fn read_json<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    serde_json::from_slice(bytes).ok()
}

/// One enrolled hub destination, shared by independent publishing and command tasks.
#[derive(Clone)]
pub(crate) struct HubTarget {
    pub(crate) hub: std::sync::Arc<HubClient>,
    pub(crate) device: uuid::Uuid,
    pub(crate) origin: crate::config::origin::Origin,
    pub(crate) tokens: crate::token_store::TokenStore,
    /// Whether the hub said that it keeps the threads of Grok (K8 Section 8.2).
    #[cfg(unix)]
    pub(crate) keeps_grok: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl HubTarget {
    /// The token of this hub, while it is not expired; `None` when it cannot be read.
    pub(crate) async fn credential(&self) -> Option<crate::token_store::Credential> {
        let tokens = self.tokens.clone();
        let credential = tokio::task::spawn_blocking(move || tokens.load())
            .await
            .ok()?
            .ok()??;
        (credential.hub == self.origin && credential.expires_at > chrono::Utc::now())
            .then_some(credential)
    }
}
