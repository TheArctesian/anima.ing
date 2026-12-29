use std::{io, net::IpAddr, time::Duration};

use chrono::{DateTime, Utc};

/// Longest failure message kept (CHK-003).
const MESSAGE_MAX: usize = 512;

#[must_use]
pub fn clean_message(text: &str) -> String {
    crate::text::clean(text, MESSAGE_MAX)
}

/// How a probe judged its own attempt (D-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Judgement {
    #[default]
    Answered,
    /// Docker `health: starting`; the evaluation records Degraded.
    Starting,
    /// Expires within the check's warning days (D-29); the evaluation records Degraded.
    Expiring,
    /// The hub could not test the target; the evaluation records Unknown.
    Unjudged,
}

/// Invert, retries and status are applied later. The message never holds a header value, a
/// body or a secret (LOG-007).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeResult {
    pub ok: bool,
    pub response_time: Option<Duration>,
    pub message: Option<String>,
    pub resolved_ip: Option<IpAddr>,
    /// For TLS and HTTPS (CHK-007).
    pub cert_not_after: Option<DateTime<Utc>>,
    /// From the RDAP reply (D-29).
    pub domain_not_after: Option<DateTime<Utc>>,
    pub judgement: Judgement,
}

impl ProbeResult {
    #[must_use]
    pub fn up(response_time: Duration) -> Self {
        Self {
            ok: true,
            response_time: Some(response_time),
            message: None,
            resolved_ip: None,
            cert_not_after: None,
            domain_not_after: None,
            judgement: Judgement::Answered,
        }
    }

    /// A listing read over SSH measures the link, not the thing checked.
    #[must_use]
    pub fn up_unmeasured() -> Self {
        Self {
            response_time: None,
            ..Self::up(Duration::ZERO)
        }
    }

    #[must_use]
    pub fn starting(failure: &Failure) -> Self {
        Self {
            ok: true,
            message: Some(clean_message(&failure.to_string())),
            judgement: Judgement::Starting,
            ..Self::up_unmeasured()
        }
    }

    #[must_use]
    pub fn unjudged(failure: &Failure) -> Self {
        Self {
            judgement: Judgement::Unjudged,
            ..Self::failed(failure)
        }
    }

    #[must_use]
    pub fn failed(failure: &Failure) -> Self {
        let text = clean_message(&failure.to_string());
        Self {
            ok: false,
            response_time: None,
            message: Some(text),
            resolved_ip: None,
            cert_not_after: None,
            domain_not_after: None,
            judgement: Judgement::Answered,
        }
    }

    #[must_use]
    pub fn via(mut self, ip: IpAddr) -> Self {
        self.resolved_ip = Some(ip);
        self
    }

    #[must_use]
    pub fn with_certificate(mut self, not_after: DateTime<Utc>) -> Self {
        self.cert_not_after = Some(not_after);
        self
    }
}

/// Why a probe failed. The messages hold no address, URL, header, body or secret.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Failure {
    #[error("the address is not permitted")]
    NotPermitted,
    #[error("the check timed out")]
    TimedOut,
    #[error("the name did not resolve")]
    Unresolved,
    #[error("the host has no address of the requested version")]
    NoAddress,
    #[error("the connection failed: {0}")]
    Connect(io::ErrorKind),
    #[error("the TLS handshake failed")]
    Handshake,
    #[error("the certificate has expired")]
    CertificateExpired,
    #[error("the certificate is not valid yet")]
    CertificateNotYetValid,
    #[error("the certificate cannot be read")]
    CertificateUnreadable,
    /// HMD-048.
    #[error("a computer of the link is reached with TCP only; this check needs ICMP or UDP")]
    TcpOnly,
    #[error("no ICMP reply")]
    NoReply,
    #[error("the ICMP socket is unavailable: {0}")]
    IcmpSocket(io::ErrorKind),
    #[error("the request failed")]
    Request,
    #[error("too many redirects")]
    TooManyRedirects,
    #[error("a redirect left HTTPS while secrets are attached")]
    InsecureRedirect,
    #[error("unexpected status {0}")]
    Status(u16),
    #[error("the keyword was not found in the first 1 MiB of the body")]
    KeywordMissing,
    #[error("the body is not JSON")]
    BodyNotJson,
    #[error("the JSON query found no value")]
    JsonQueryMissing,
    #[error("the JSON value is not the expected one")]
    JsonMismatch,
    #[error("a secret of the configuration is missing")]
    SecretMissing,
    #[error("the configuration is not valid")]
    BadConfig,
    #[error("the DNS lookup failed")]
    DnsLookup,
    #[error("the DNS answer is not the expected one")]
    DnsMismatch,
    #[error("this check type is not probed by the hub")]
    NotProbed,
    /// SEC-003.
    #[error("the check secrets cannot be opened")]
    Secrets,
    /// Secrets given for another destination, version or user name are not sent (SEC-005).
    #[error("the check secrets do not match its configuration")]
    SecretsUnbound,
    /// Nothing is sent (SEC-010), and the text names no host (LOG-007).
    #[error(
        "the device host changed after the SNMP secrets were entered, so they are not sent: \
         enter the community or the v3 passwords again"
    )]
    SecretsForOtherHost,
    /// CHK-002.
    #[error("no push received")]
    NoPush,
    #[error("this check runs through the SSH link")]
    NeedsLink,
    /// The text holds no host, address, device text or secret (LOG-007).
    #[error("the SSH link failed: {0}")]
    Link(String),
    #[error("the command output was longer than the hub reads")]
    OutputCut,
    #[error("the command exited with an error")]
    CommandFailed,
    #[error("the command output cannot be read")]
    OutputUnreadable,
    #[error("the Anima OS Docker socket is restricted for the SSH account")]
    DockerRestricted,
    #[error("the container was not found")]
    ContainerNotFound,
    /// The state class is one of the fixed words of the Docker parser, never device text.
    #[error("the container is {0}")]
    ContainerState(&'static str),
    #[error("the container health check is still starting")]
    ContainerStarting,
    #[error("the unit was not found")]
    UnitNotFound,
    /// The state class is one of the fixed words of the systemd parser, never device text.
    #[error("the unit is {0}")]
    UnitState(&'static str),
    /// D-4.
    #[error("Tailscale ping needs the LocalAPI proxy (ANIMA_TAILSCALE_LOCALAPI)")]
    NeedsLocalApi,
    #[error("the target has no Tailscale address the hub may ping")]
    NoTailnetAddress,
    #[error("the Tailscale ping got no answer")]
    PingFailed,
    #[error("the LocalAPI proxy refused the ping")]
    ProxyRefused,
    #[error("the LocalAPI proxy reply cannot be read")]
    ProxyReplyUnreadable,
    #[error("the LocalAPI proxy reply was longer than the hub reads")]
    ProxyReplyTooLong,
    #[error("the SNMP reply cannot be read")]
    SnmpMalformed,
    /// The RFC 3416 name of the error status, from a fixed table.
    #[error("the agent answered with error {0}")]
    SnmpError(&'static str),
    /// The fixed word for the exception or null the binding holds.
    #[error("the OID has no value ({0})")]
    SnmpNoValue(&'static str),
    #[error("the SNMP value is not the expected one")]
    SnmpMismatch,
    /// The USM statistic of a Report, from a fixed table (RFC 3414 Section 5).
    #[error("the agent refused the request: {0}")]
    SnmpReport(&'static str),
    #[error("the SNMP reply failed authentication")]
    SnmpAuthentication,
    #[error("the SNMP reply was not authenticated")]
    SnmpUnauthenticated,
    /// Domain expiry checks read RDAP through the scheduler's shared state, never `probe`.
    #[error("this check reads RDAP through the scheduler")]
    NeedsRdap,
    #[error("the IANA bootstrap names no RDAP service for this domain")]
    NoRdapService,
    #[error("an RDAP address is not HTTPS")]
    RdapNotHttps,
    #[error("the RDAP answer was longer than the hub reads")]
    RdapTooLong,
    #[error("the RDAP answer cannot be read")]
    RdapUnreadable,
    /// Fixed text: the domain is not echoed (LOG-007).
    #[error(
        "the registry does not know this domain: check that it is the registered domain, \
         such as example.com rather than www.example.com"
    )]
    DomainNotFound,
    #[error("the RDAP reply gives no expiry date")]
    NoExpiryDate,
    #[error("the domain registration expires within its warning days")]
    DomainExpiring,
    #[error("the domain registration has expired")]
    DomainExpired,
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Connect(error.kind())
    }
}
