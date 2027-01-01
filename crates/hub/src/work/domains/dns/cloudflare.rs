//! The API of Cloudflare for the domains and records of one token
//! (<https://developers.cloudflare.com/api/resources/dns/>). Each request goes through the
//! [`Caller`] of the hub, which follows no redirect and tries no request twice.

use std::time::Duration;

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use super::{
    model::{Content, Domain, DomainState, Record},
    provider::{Fault, clean, visible},
};
use crate::fleet::cloud_servers::providers::{Answer, Call, Caller, Method};

const API: &str = "https://api.cloudflare.com/client/v4";
/// The page that makes a token, with the right to change each area of a domain that a link can
/// name, for all accounts and all domains. It asks for no right over the account itself, so the
/// token cannot make more tokens
/// (<https://developers.cloudflare.com/fundamentals/api/how-to/account-owned-token-template/>).
pub(super) const TOKEN_LINK: &str = "https://dash.cloudflare.com/profile/api-tokens?permissionGroupKeys=%5B%7B%22key%22%3A%22zone%22%2C%22type%22%3A%22edit%22%7D%2C%7B%22key%22%3A%22dns%22%2C%22type%22%3A%22edit%22%7D%2C%7B%22key%22%3A%22zone_settings%22%2C%22type%22%3A%22edit%22%7D%2C%7B%22key%22%3A%22ssl_and_certificates%22%2C%22type%22%3A%22edit%22%7D%2C%7B%22key%22%3A%22page_rules%22%2C%22type%22%3A%22edit%22%7D%2C%7B%22key%22%3A%22firewall_services%22%2C%22type%22%3A%22edit%22%7D%2C%7B%22key%22%3A%22cache%22%2C%22type%22%3A%22purge%22%7D%2C%7B%22key%22%3A%22analytics%22%2C%22type%22%3A%22read%22%7D%5D&accountId=*&zoneId=all&name=Anima";
/// The Global API Key signs in as the person and can do everything.
const GLOBAL_KEY: &str = "cfk_";
/// The largest page of domains.
const DOMAINS: u32 = 50;
const RECORDS: u32 = 500;
const MOST_PAGES: u32 = 50;
/// Reads are asked at most this many times when the provider has a fault.
const READS: u8 = 3;
/// One whole list takes no longer, so that the last look at a name before a write and the write
/// are over when [`super::proposal::settles`] lets a later read decide the result.
const LIST_TIME: Duration = Duration::from_secs(45);
const LIST_BYTES: usize = 32 * 1024 * 1024;
/// Cloudflare writes the automatic time as this number.
const AUTOMATIC: i32 = 1;

/// Why a text is not a token of Cloudflare that Anima takes.
pub(super) fn refusal(token: &str) -> Option<&'static str> {
    if token.starts_with(GLOBAL_KEY) {
        return Some("This is the Global API Key, which can do everything. Make an API token.");
    }
    let plain = (20..=512).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_graphic());
    (!plain).then_some("Paste the whole token, in one line.")
}

/// One account. No `Debug`: it holds the token (LOG-007).
pub(super) struct Cloudflare<'a> {
    pub caller: &'a dyn Caller,
    pub token: Zeroizing<String>,
}

#[derive(Deserialize)]
struct Page<T> {
    success: bool,
    result: Vec<T>,
    result_info: Option<Pages>,
}

#[derive(Deserialize)]
struct Pages {
    total_pages: Option<u32>,
}

#[derive(Deserialize)]
struct Zone {
    id: String,
    name: String,
    status: Option<String>,
    #[serde(default)]
    paused: bool,
    account: Option<Owner>,
}

#[derive(Deserialize)]
struct Owner {
    name: Option<String>,
}

#[derive(Deserialize)]
struct Row {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    name: String,
    /// Some kinds, such as LOC, can have none.
    #[serde(default)]
    content: String,
    #[serde(default)]
    ttl: i32,
    #[serde(default)]
    proxied: bool,
    comment: Option<String>,
}

#[derive(Deserialize)]
struct Written {
    success: bool,
    result: Row,
}

impl Zone {
    fn domain(self) -> Option<Domain> {
        let state = match self.status.as_deref() {
            _ if self.paused => DomainState::Paused,
            Some("active") => DomainState::Active,
            _ => DomainState::Pending,
        };
        Some(Domain {
            state,
            name: clean(&self.name).to_ascii_lowercase(),
            owner: clean(&self.account.and_then(|one| one.name).unwrap_or_default()),
            id: identifier(self.id)?,
        })
    }
}

impl Row {
    fn record(self) -> Option<Record> {
        // Whole, because a person compares it and a cut would hide a change of its end.
        let value = visible(&self.content);
        let value = if self.kind == "TXT" {
            unquoted(&value).to_owned()
        } else {
            value
        };
        Some(Record {
            id: identifier(self.id)?,
            content: Content {
                kind: clean(&self.kind),
                name: clean(&self.name).to_ascii_lowercase(),
                value,
                ttl: Some(self.ttl).filter(|ttl| *ttl > AUTOMATIC),
                proxied: self.proxied,
            },
            note: clean(&self.comment.unwrap_or_default()),
        })
    }
}

/// A TXT value of one part without its quotation marks. Anima writes no value with one inside.
fn unquoted(value: &str) -> &str {
    (value.strip_prefix('"'))
        .and_then(|left| left.strip_suffix('"'))
        .filter(|inner| !inner.contains('"'))
        .unwrap_or(value)
}

/// An identifier of Cloudflare is 32 hex digits, so it is safe in an address.
fn identifier(id: String) -> Option<String> {
    (id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())).then_some(id)
}

fn body(content: &Content, note: &str) -> Value {
    let value = if content.kind == "TXT" {
        format!("\"{}\"", content.value)
    } else {
        content.value.clone()
    };
    json!({
        "type": content.kind, "name": content.name, "content": value,
        "ttl": content.ttl.unwrap_or(AUTOMATIC), "proxied": content.proxied, "comment": note,
    })
}

impl Cloudflare<'_> {
    pub async fn domains(&self) -> Result<Vec<Domain>, Fault> {
        let zones: Vec<Zone> = self.pages("zones?order=name", DOMAINS).await?;
        let domains: Option<Vec<Domain>> = zones.into_iter().map(Zone::domain).collect();
        domains.ok_or(Fault::Unavailable)
    }

    /// Each record of the domain. A list that is not complete is an error, because a conflict
    /// could be in the part that is missing.
    pub async fn records(&self, domain: &str) -> Result<Vec<Record>, Fault> {
        let rows: Vec<Row> = self.pages(&rows_of(domain)?, RECORDS).await?;
        let records: Option<Vec<Record>> = rows.into_iter().map(Row::record).collect();
        records.ok_or(Fault::Unavailable)
    }

    /// The ID of the new record.
    pub async fn create(
        &self,
        domain: &str,
        (content, note): (&Content, &str),
    ) -> Result<String, Fault> {
        self.write(Method::Post, rows_of(domain)?, &body(content, note))
            .await
    }

    pub async fn replace(
        &self,
        (domain, record): (&str, &str),
        (content, note): (&Content, &str),
    ) -> Result<String, Fault> {
        let path = row_of(domain, record)?;
        self.write(Method::Patch, path, &body(content, note)).await
    }

    pub async fn remove(&self, domain: &str, record: &str) -> Result<(), Fault> {
        match self
            .send(Method::Delete, &row_of(domain, record)?, None)
            .await
        {
            Ok(_) | Err(Fault::NotFound) => Ok(()),
            Err(fault) => Err(fault),
        }
    }

    async fn write(&self, method: Method, path: String, body: &Value) -> Result<String, Fault> {
        let answer = self.send(method, &path, Some(body)).await?;
        // An answer that cannot be read says nothing certain about the write.
        let written: Written = decoded(&answer)?;
        (identifier(written.result.id).filter(|_| written.success)).ok_or(Fault::Unavailable)
    }

    async fn pages<T: DeserializeOwned>(&self, path: &str, size: u32) -> Result<Vec<T>, Fault> {
        (tokio::time::timeout(LIST_TIME, self.each_page(path, size)).await)
            .unwrap_or(Err(Fault::Unavailable))
    }

    async fn each_page<T: DeserializeOwned>(&self, path: &str, size: u32) -> Result<Vec<T>, Fault> {
        let mut bytes = 0;
        let joint = if path.contains('?') { '&' } else { '?' };
        let mut rows = Vec::new();
        for number in 1..=MOST_PAGES {
            let page = format!("{path}{joint}per_page={size}&page={number}");
            let answer = self.read(&page).await?;
            bytes += answer.body.len();
            if bytes > LIST_BYTES {
                return Err(Fault::TooMany);
            }
            let page: Page<T> = decoded(&answer)?;
            if !page.success {
                return Err(Fault::Unavailable);
            }
            rows.extend(page.result);
            let all = page.result_info.and_then(|pages| pages.total_pages);
            if number >= all.ok_or(Fault::Unavailable)? {
                return Ok(rows);
            }
        }
        Err(Fault::TooMany)
    }

    async fn read(&self, path: &str) -> Result<Answer, Fault> {
        let mut answer = self.send(Method::Get, path, None).await;
        for _ in 1..READS {
            if !matches!(answer, Err(Fault::Unavailable)) {
                break;
            }
            answer = self.send(Method::Get, path, None).await;
        }
        answer
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Answer, Fault> {
        let mut call = Call::new(method, format!("{API}/{path}"))
            .header("authorization", format!("Bearer {}", *self.token))
            .header("accept", "application/json");
        if let Some(body) = body {
            call = call.body("application/json", body.to_string().into_bytes());
        }
        let answer = (self.caller.send(call).await).map_err(|_| Fault::Unavailable)?;
        match fault(&answer, &self.token) {
            None => Ok(answer),
            Some(fault) => Err(fault),
        }
    }
}

fn rows_of(domain: &str) -> Result<String, Fault> {
    let domain = identifier(domain.to_owned()).ok_or(Fault::NotFound)?;
    Ok(format!("zones/{domain}/dns_records"))
}

fn row_of(domain: &str, record: &str) -> Result<String, Fault> {
    let record = identifier(record.to_owned()).ok_or(Fault::NotFound)?;
    Ok(format!("{}/{record}", rows_of(domain)?))
}

/// What an answer that is not a success means. The words of the provider never carry the token on
/// (LOG-007).
fn fault(answer: &Answer, token: &str) -> Option<Fault> {
    let said = || {
        let body: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
        let words = body["errors"][0]["message"].as_str().unwrap_or_default();
        clean(&words.replace(token, "…"))
    };
    match answer.status {
        200..=299 => None,
        401 | 403 => Some(Fault::Token),
        404 | 410 => Some(Fault::NotFound),
        429 => Some(Fault::Limited),
        400..=499 => Some(Fault::Refused(said())),
        _ => Some(Fault::Unavailable),
    }
}

fn decoded<T: DeserializeOwned>(answer: &Answer) -> Result<T, Fault> {
    serde_json::from_slice(&answer.body).map_err(|_| Fault::Unavailable)
}
