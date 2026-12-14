//! The answers of the ACME authority (RFC 8555 Section 7.1), read as hostile input: each address
//! must be `https` on the host of the directory, a token must be base64url of a sane length, an
//! order of one name has one authorization, and the first certificate of a chain must name the
//! name, hold the key of the request, be valid now and be no authority. Pure.

use chrono::{DateTime, Utc};
use reqwest::Url;
use serde::Deserialize;

use super::acme::OrderState;
use crate::work::routes::names::RouteName;

/// The shortest and the longest token of a challenge: at least 128 bits (RFC 8555 Section 8.1).
const TOKEN_LENGTH: std::ops::RangeInclusive<usize> = 22..=256;

/// Why an answer of the authority cannot be used. Holds none of the answer (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the answer of the ACME authority cannot be read")]
pub struct Unreadable;

/// The addresses of the directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directory {
    /// `newNonce`.
    pub nonce: Url,
    /// `newAccount`.
    pub account: Url,
    /// `newOrder`.
    pub order: Url,
}

/// An order as the authority shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderBody {
    pub status: OrderState,
    pub authorization: Url,
    pub finalize: Url,
    pub certificate: Option<Url>,
}

/// The challenge `DNS-01` of an authorization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DnsChallenge {
    pub url: Url,
    pub token: String,
}

#[derive(Deserialize)]
struct RawDirectory {
    #[serde(rename = "newNonce")]
    nonce: String,
    #[serde(rename = "newAccount")]
    account: String,
    #[serde(rename = "newOrder")]
    order: String,
}

#[derive(Deserialize)]
struct RawOrder {
    status: String,
    #[serde(default)]
    authorizations: Vec<String>,
    finalize: String,
    certificate: Option<String>,
}

#[derive(Deserialize)]
struct RawAuthorization {
    challenges: Vec<RawChallenge>,
}

#[derive(Deserialize)]
struct RawChallenge {
    #[serde(rename = "type")]
    kind: String,
    url: String,
    token: Option<String>,
}

/// The directory at `base`.
///
/// # Errors
/// [`Unreadable`] for a body that is not a directory or an address on a different host.
pub fn directory(body: &[u8], base: &Url) -> Result<Directory, Unreadable> {
    let raw: RawDirectory = serde_json::from_slice(body).map_err(|_| Unreadable)?;
    Ok(Directory {
        nonce: address(&raw.nonce, base)?,
        account: address(&raw.account, base)?,
        order: address(&raw.order, base)?,
    })
}

/// An order of one name.
///
/// # Errors
/// [`Unreadable`] for an unknown state, a number of authorizations that is not one, or an
/// address on a different host.
pub fn order(body: &[u8], base: &Url) -> Result<OrderBody, Unreadable> {
    let raw: RawOrder = serde_json::from_slice(body).map_err(|_| Unreadable)?;
    let [authorization] = raw.authorizations.as_slice() else {
        return Err(Unreadable);
    };
    Ok(OrderBody {
        status: state(&raw.status)?,
        authorization: address(authorization, base)?,
        finalize: address(&raw.finalize, base)?,
        certificate: raw.certificate.map(|url| address(&url, base)).transpose()?,
    })
}

/// The challenge `DNS-01` of an authorization.
///
/// # Errors
/// [`Unreadable`] when there is none, or its token or address is not valid.
pub fn dns_challenge(body: &[u8], base: &Url) -> Result<DnsChallenge, Unreadable> {
    let raw: RawAuthorization = serde_json::from_slice(body).map_err(|_| Unreadable)?;
    let challenge = raw
        .challenges
        .into_iter()
        .find(|challenge| challenge.kind == "dns-01")
        .ok_or(Unreadable)?;
    let token = challenge
        .token
        .filter(|token| valid_token(token))
        .ok_or(Unreadable)?;
    Ok(DnsChallenge {
        url: address(&challenge.url, base)?,
        token,
    })
}

#[derive(Deserialize)]
struct RawProblem {
    #[serde(rename = "type")]
    kind: String,
}

/// Whether a refusal says that the nonce was not valid (RFC 8555 Section 6.5), which the client
/// answers with one new try.
#[must_use]
pub fn is_bad_nonce(body: &[u8]) -> bool {
    serde_json::from_slice::<RawProblem>(body)
        .is_ok_and(|problem| problem.kind == "urn:ietf:params:acme:error:badNonce")
}

/// The state of an order.
///
/// # Errors
/// [`Unreadable`] for a state that RFC 8555 does not name.
pub fn state(text: &str) -> Result<OrderState, Unreadable> {
    match text {
        "pending" => Ok(OrderState::Pending),
        "ready" => Ok(OrderState::Ready),
        "processing" => Ok(OrderState::Processing),
        "valid" => Ok(OrderState::Valid),
        "invalid" => Ok(OrderState::Invalid),
        _ => Err(Unreadable),
    }
}

/// The end of the validity of the first certificate of `chain_pem`. That certificate must name
/// `name`, hold `public_key` (the bits of the public key of the request), be valid at `now` and
/// not be an authority.
///
/// # Errors
/// [`Unreadable`] when the chain does not start with such a certificate.
pub fn not_after(
    chain_pem: &str,
    name: &RouteName,
    public_key: &[u8],
    now: DateTime<Utc>,
) -> Result<DateTime<Utc>, Unreadable> {
    let (_, pem) =
        x509_parser::pem::parse_x509_pem(chain_pem.as_bytes()).map_err(|_| Unreadable)?;
    let leaf = pem.parse_x509().map_err(|_| Unreadable)?;
    let alternative = leaf
        .subject_alternative_name()
        .map_err(|_| Unreadable)?
        .ok_or(Unreadable)?;
    let named = alternative.value.general_names.iter().any(|general| {
        matches!(general, x509_parser::extensions::GeneralName::DNSName(dns)
            if dns.eq_ignore_ascii_case(name.as_str()))
    });
    let own_key = leaf.public_key().subject_public_key.data.as_ref() == public_key;
    let at =
        x509_parser::time::ASN1Time::from_timestamp(now.timestamp()).map_err(|_| Unreadable)?;
    if !named || !own_key || leaf.is_ca() || !leaf.validity().is_valid_at(at) {
        return Err(Unreadable);
    }
    DateTime::from_timestamp(leaf.validity().not_after.timestamp(), 0).ok_or(Unreadable)
}

/// An address of the authority: `https`, on the host and port of `base`.
///
/// # Errors
/// [`Unreadable`] for any other address.
pub fn address(text: &str, base: &Url) -> Result<Url, Unreadable> {
    let url = Url::parse(text).map_err(|_| Unreadable)?;
    let same = url.scheme() == "https"
        && url.host_str() == base.host_str()
        && url.port_or_known_default() == base.port_or_known_default()
        && url.username().is_empty()
        && url.password().is_none();
    same.then_some(url).ok_or(Unreadable)
}

fn valid_token(token: &str) -> bool {
    TOKEN_LENGTH.contains(&token.len())
        && token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}
