//! The DNS zone of the hub at Cloudflare (R-NEW-odhost44): the records of the challenges, written
//! and removed through the API (`zones/{zone}/dns_records`) with a token that may edit the DNS of
//! one zone only. The token comes from a file of the hub (SEC-004), stays in a [`Secret`], goes
//! only into the header `Authorization` of a request to the API over TLS, and is in no log, no
//! error and no `Debug` (LOG-007). I/O edge.

use std::fmt;

use async_trait::async_trait;
use reqwest::{
    Method, Url,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue},
};
use serde::Deserialize;
use serde_json::json;

use super::{
    dns01::{DnsZone, RecordId, ZoneError},
    egress::{Egress, Request},
};
use crate::fleet::{credentials::Secret, targets::AddressPolicy};

/// The API of Cloudflare.
pub const API: &str = "https://api.cloudflare.com/client/v4/";
/// The time a record of a challenge lives in caches: the shortest that Cloudflare permits.
const TTL: u32 = 60;

/// Why the settings of the zone are refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ZoneSettingsError {
    #[error("the zone identifier of Cloudflare is not 32 hex digits")]
    ZoneId,
    #[error("the token file of Cloudflare is empty or not one line")]
    Token,
}

/// The zone of the hub at Cloudflare.
pub struct Cloudflare {
    api: Url,
    zone_id: String,
    domain: String,
    token: Secret,
    egress: Egress,
}

/// Shows the zone and the domain, never the token.
impl fmt::Debug for Cloudflare {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Cloudflare")
            .field("zone_id", &self.zone_id)
            .field("domain", &self.domain)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct Envelope {
    success: bool,
    result: Option<Created>,
}

#[derive(Deserialize)]
struct Created {
    id: String,
}

#[derive(Deserialize)]
struct Listing {
    success: bool,
    #[serde(default)]
    result: Vec<Listed>,
}

#[derive(Deserialize)]
struct Listed {
    id: String,
    #[serde(default)]
    content: String,
}

impl Cloudflare {
    /// The zone `zone_id` of the domain `domain`, with the contents of the token file.
    ///
    /// # Errors
    /// [`ZoneSettingsError`] for a zone identifier that is not 32 hex digits or a token that is
    /// empty, has more than one line or is not visible ASCII.
    pub fn new(
        (zone_id, domain): (&str, &str),
        token_file: &Secret,
        policy: AddressPolicy,
    ) -> Result<Self, ZoneSettingsError> {
        let api = Url::parse(API).map_err(|_| ZoneSettingsError::ZoneId)?;
        Self::at(api, (zone_id, domain), token_file, Egress::new(policy))
    }

    pub(super) fn at(
        api: Url,
        (zone_id, domain): (&str, &str),
        token_file: &Secret,
        egress: Egress,
    ) -> Result<Self, ZoneSettingsError> {
        let zone_valid =
            zone_id.len() == 32 && zone_id.bytes().all(|byte| byte.is_ascii_hexdigit());
        if !zone_valid {
            return Err(ZoneSettingsError::ZoneId);
        }
        Ok(Self {
            api,
            zone_id: zone_id.to_ascii_lowercase(),
            domain: domain.trim_end_matches('.').to_ascii_lowercase(),
            token: token(token_file)?,
            egress,
        })
    }

    fn records(&self) -> Result<Url, ZoneError> {
        let path = format!("zones/{}/dns_records/", self.zone_id);
        self.api.join(&path).map_err(|_| ZoneError::Unreadable)
    }

    fn headers(&self) -> Result<HeaderMap, ZoneError> {
        let mut bearer = b"Bearer ".to_vec();
        bearer.extend_from_slice(self.token.expose());
        let mut value = HeaderValue::from_bytes(&bearer).map_err(|_| ZoneError::Unauthorised)?;
        value.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, value);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        Ok(headers)
    }
}

#[async_trait]
impl DnsZone for Cloudflare {
    fn domain(&self) -> &str {
        &self.domain
    }

    async fn put_txt(&self, name: &str, value: &str) -> Result<RecordId, ZoneError> {
        let body = json!({ "type": "TXT", "name": name, "content": value, "ttl": TTL });
        let request = Request {
            method: Method::POST,
            url: self.records()?,
            headers: self.headers()?,
            body: Some(body.to_string().into_bytes()),
        };
        let reply = self
            .egress
            .send(request)
            .await
            .map_err(|_| ZoneError::Unavailable)?;
        refused(reply.status)?;
        let envelope: Envelope =
            serde_json::from_slice(&reply.body).map_err(|_| ZoneError::Unreadable)?;
        let created = envelope
            .result
            .filter(|_| envelope.success)
            .ok_or(ZoneError::Refused)?;
        RecordId::parse(&created.id).ok_or(ZoneError::Unreadable)
    }

    async fn remove(&self, record: &RecordId) -> Result<(), ZoneError> {
        let url = self
            .records()?
            .join(record.as_str())
            .map_err(|_| ZoneError::Unreadable)?;
        let request = Request {
            method: Method::DELETE,
            url,
            headers: self.headers()?,
            body: None,
        };
        let reply = self
            .egress
            .send(request)
            .await
            .map_err(|_| ZoneError::Unavailable)?;
        if reply.status == 404 {
            return Ok(());
        }
        refused(reply.status)
    }

    /// Lists the records `TXT` of exactly `name` (one page of up to 100) and keeps those that
    /// hold `value`, with or without the quotes that Cloudflare may add.
    async fn find_txt(&self, name: &str, value: &str) -> Result<Vec<RecordId>, ZoneError> {
        let mut url = self.records()?;
        url.query_pairs_mut()
            .append_pair("type", "TXT")
            .append_pair("name", name)
            .append_pair("per_page", "100");
        let request = Request {
            method: Method::GET,
            url,
            headers: self.headers()?,
            body: None,
        };
        let reply = self
            .egress
            .send(request)
            .await
            .map_err(|_| ZoneError::Unavailable)?;
        refused(reply.status)?;
        let listing: Listing =
            serde_json::from_slice(&reply.body).map_err(|_| ZoneError::Unreadable)?;
        if !listing.success {
            return Err(ZoneError::Refused);
        }
        Ok(listing
            .result
            .iter()
            .filter(|record| record.content.trim_matches('"') == value)
            .filter_map(|record| RecordId::parse(&record.id))
            .collect())
    }
}

/// The token of the file: one line of visible ASCII, with the end of the line removed.
fn token(file: &Secret) -> Result<Secret, ZoneSettingsError> {
    let text = file.expose();
    let end = text
        .iter()
        .rposition(|byte| !byte.is_ascii_whitespace())
        .map_or(0, |last| last + 1);
    let line = &text[..end];
    let valid = !line.is_empty() && line.iter().all(u8::is_ascii_graphic);
    if valid {
        Ok(Secret::new(line.to_vec()))
    } else {
        Err(ZoneSettingsError::Token)
    }
}

/// The error of a status that is not a success.
const fn refused(status: u16) -> Result<(), ZoneError> {
    match status {
        200..=299 => Ok(()),
        401 | 403 => Err(ZoneError::Unauthorised),
        429 | 500..=599 => Err(ZoneError::Unavailable),
        _ => Err(ZoneError::Refused),
    }
}
