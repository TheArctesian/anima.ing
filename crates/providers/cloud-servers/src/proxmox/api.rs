//! The calls of the Proxmox VE API, each to the one address that the person typed.

use std::fmt::Write as _;

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use zeroize::Zeroizing;

use super::form;
use crate::{
    Answer, Call, Caller, Credentials, FieldFault, Method, ProviderError,
    error::clean,
    rest::{decoded, part},
};

/// Reads are asked at most this many times when Proxmox does not answer.
const READS: u8 = 3;

pub struct Api<'a> {
    caller: &'a dyn Caller,
    /// `https://host:port`.
    address: String,
    authorization: Zeroizing<String>,
    pinned: Option<[u8; 32]>,
}

#[derive(Deserialize)]
struct Envelope<T> {
    data: T,
}

#[derive(Deserialize)]
struct Task {
    status: String,
    exitstatus: Option<String>,
}

impl<'a> Api<'a> {
    pub fn open(credentials: &Credentials, caller: &'a dyn Caller) -> Result<Self, FieldFault> {
        let address = form::address(credentials.get("url").unwrap_or_default())?;
        let token = form::token(credentials.get("token").unwrap_or_default())?;
        Ok(Self {
            caller,
            address,
            authorization: Zeroizing::new(format!("PVEAPIToken={token}")),
            pinned: (credentials.get("fingerprint"))
                .map(form::fingerprint)
                .transpose()?,
        })
    }

    /// The host and the port.
    pub fn host(&self) -> &str {
        self.address.trim_start_matches("https://")
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ProviderError> {
        let mut answer = self.send(Method::Get, path, &[]).await;
        for _ in 1..READS {
            if !matches!(answer, Err(ProviderError::Unavailable)) {
                break;
            }
            answer = self.send(Method::Get, path, &[]).await;
        }
        Ok(decoded::<Envelope<T>>(&answer?)?.data)
    }

    /// A change, sent once. `form` can have the same key more than once, for a list.
    pub async fn change<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<T, ProviderError> {
        Ok(decoded::<Envelope<T>>(&self.send(method, path, form).await?)?.data)
    }

    /// A change that Proxmox does in the background: the identifier of its task.
    pub async fn task(
        &self,
        method: Method,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<String, ProviderError> {
        self.change(method, path, form).await
    }

    /// Whether the task is done. A task that failed is a refusal with its last words.
    pub async fn is_done(&self, task: &str) -> Result<bool, ProviderError> {
        let node = (task.strip_prefix("UPID:"))
            .and_then(|rest| rest.split(':').next())
            .ok_or(ProviderError::Unexpected)?;
        let path = format!("nodes/{}/tasks/{}/status", part(node)?, encoded(task));
        let task: Task = self.get(&path).await?;
        if task.status != "stopped" {
            return Ok(false);
        }
        match task.exitstatus.as_deref() {
            Some(exit) if exit == "OK" || exit.starts_with("WARNINGS") => Ok(true),
            exit => Err(ProviderError::Refused(clean(
                exit.unwrap_or("The task stopped and gave no reason."),
            ))),
        }
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<Answer, ProviderError> {
        let mut call = Call::new(method, format!("{}/api2/json/{path}", self.address))
            .header("authorization", self.authorization.as_str())
            .header("accept", "application/json");
        call.own_address = true;
        call.pinned = self.pinned;
        if !form.is_empty() {
            let fields: Vec<Zeroizing<String>> = (form.iter())
                .map(|(key, value)| Zeroizing::new(format!("{key}={}", encoded(value))))
                .collect();
            let fields: Vec<&str> = fields.iter().map(|field| field.as_str()).collect();
            // A form and not JSON: older releases read a list in a form only.
            call = call.body(
                "application/x-www-form-urlencoded",
                fields.join("&").into_bytes(),
            );
        }
        let answer = self.caller.send(call).await;
        let answer = answer.map_err(|_| ProviderError::Unavailable)?;
        if (200..300).contains(&answer.status) {
            Ok(answer)
        } else {
            Err(refusal(&answer))
        }
    }
}

/// Each byte that is not plain as `%XX`, for a form and for one part of a path.
fn encoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Proxmox answers 500 for most refusals, with the reason in its message.
fn refusal(answer: &Answer) -> ProviderError {
    let body: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
    let mut words = body["message"].as_str().unwrap_or_default().to_owned();
    for (field, rule) in body["errors"].as_object().into_iter().flatten() {
        let _ = write!(words, " {field}: {}", rule.as_str().unwrap_or_default());
    }
    let words = clean(&words);
    if answer.status != 500 || words.is_empty() {
        return ProviderError::of(answer.status, Some(&words));
    }
    let small = words.to_ascii_lowercase();
    let says = |part: &str| small.contains(part);
    if says("configuration file") && says("does not exist") {
        ProviderError::NotFound
    } else if says("is locked") || says("can't lock") || says("got timeout") {
        ProviderError::Busy
    } else {
        ProviderError::Refused(words)
    }
}
