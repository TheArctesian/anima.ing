//! The Anima.ing account, apart from every hub (HM-T68): the device authorization of `WorkOS`
//! `AuthKit` as a public client with no secret (HMD-032), and the figures of the plan from the
//! site (`contracts/account-usage.md`). Endpoints and fields as the application uses them
//! (`apps/desktop/src-tauri/src/cloud/workos.rs`). No cookie, redirect or proxy, and no error
//! holds a token or a body (CMD-014).

use reqwest::{Client, StatusCode, redirect};
use serde::Deserialize;
use zeroize::Zeroizing;

/// The client ID of the application is public (HMD-035); a build may name another.
pub const CLIENT_ID: &str = match option_env!("ANIMA_CLOUD_CLIENT_ID") {
    Some(id) => id,
    None => "client_01M7M1VFKREYV6H5714SDVS4E6",
};

/// The site of the account (HCL-002).
pub const CLOUD_URL: &str = match option_env!("ANIMA_CLOUD_URL") {
    Some(url) => url,
    None => "https://cloud.anima.ing",
};

const DEVICE_URL: &str = "https://api.workos.com/user_management/authorize/device";
const TOKEN_URL: &str = "https://api.workos.com/user_management/authenticate";
const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// The answer of the site holds a line for each day of each hub; this is well over it.
const MAX_ANSWER: usize = 1024 * 1024;

/// The page waits 10 seconds for the figures (`contracts/account-usage.md` Section 3).
const USAGE_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CloudError {
    /// No sign-in, or one that `WorkOS` or the site no longer takes.
    #[error("the Anima.ing account is not signed in")]
    SignedOut,
    #[error("the sign-in was denied")]
    Denied,
    #[error("the sign-in code expired")]
    Expired,
    /// `409 not_ready`: the account has no hosted hub yet.
    #[error("the Anima.ing account has no hosted hub")]
    NoHub,
    #[error("the Anima.ing account did not answer")]
    Unavailable,
}

/// The device code stays in the program and is never shown.
pub struct DeviceCode {
    pub secret: Zeroizing<String>,
    pub user_code: String,
    pub page: String,
    pub interval: u64,
}

/// No `Debug`: they are secrets.
pub struct Tokens {
    pub access: Zeroizing<String>,
    pub refresh: Zeroizing<String>,
}

pub enum Poll {
    Waiting,
    /// `slow_down`: wait 5 seconds more before the next poll.
    SlowDown,
    SignedIn(Tokens),
}

#[derive(Deserialize)]
struct DeviceAnswer {
    device_code: String,
    user_code: String,
    verification_uri_complete: String,
    #[serde(default = "five")]
    interval: u64,
}

const fn five() -> u64 {
    5
}

#[derive(Deserialize)]
struct TokenAnswer {
    access_token: String,
    refresh_token: String,
}

#[derive(Deserialize)]
struct ErrorAnswer {
    error: ErrorCode,
}

/// `WorkOS` answers `{"error": "..."}`, the site `{"error": {"code": "..."}}`.
#[derive(Deserialize)]
#[serde(untagged)]
enum ErrorCode {
    Text(String),
    Coded { code: String },
}

/// # Errors
/// [`CloudError::Unavailable`] when `WorkOS` gives no code.
pub async fn start() -> Result<DeviceCode, CloudError> {
    let (status, body) = send(client()?.post(DEVICE_URL).form(&[("client_id", CLIENT_ID)])).await?;
    device_code(status, &body)
}

/// # Errors
/// A [`CloudError`] when the sign-in was denied, expired or failed.
pub async fn poll(device_code: &str) -> Result<Poll, CloudError> {
    let form = [
        ("grant_type", DEVICE_GRANT),
        ("device_code", device_code),
        ("client_id", CLIENT_ID),
    ];
    let (status, body) = send(client()?.post(TOKEN_URL).form(&form)).await?;
    polled(status, &body)
}

/// A new access token; `WorkOS` may give a new refresh token too.
///
/// # Errors
/// [`CloudError::SignedOut`] when `WorkOS` no longer takes `refresh_token`.
pub async fn refresh(refresh_token: &str) -> Result<Tokens, CloudError> {
    let form = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", CLIENT_ID),
    ];
    let (status, body) = send(client()?.post(TOKEN_URL).form(&form)).await?;
    match polled(status, &body)? {
        Poll::SignedIn(tokens) => Ok(tokens),
        Poll::Waiting | Poll::SlowDown => Err(CloudError::SignedOut),
    }
}

/// `POST <cloud>/v1/hub/usage`, the route that the application reads (HMD-073).
///
/// # Errors
/// [`CloudError::SignedOut`] for `401`, [`CloudError::NoHub`] for `409 not_ready`, else
/// [`CloudError::Unavailable`].
pub async fn usage(access: &str) -> Result<serde_json::Value, CloudError> {
    let request = client()?
        .post(format!("{CLOUD_URL}/v1/hub/usage"))
        .bearer_auth(access)
        .timeout(USAGE_WAIT);
    let (status, body) = send(request).await?;
    figures(status, &body)
}

pub(crate) async fn resources(
    access: &str,
    read: &crate::cloud::Read,
) -> Result<serde_json::Value, CloudError> {
    let (path, body) = read.request();
    let request = client()?
        .post(format!("{CLOUD_URL}/v1/hub/{path}"))
        .bearer_auth(access)
        .timeout(USAGE_WAIT)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string());
    let (status, body) = send(request).await?;
    figures(status, &body)
}

fn client() -> Result<Client, CloudError> {
    Client::builder()
        .redirect(redirect::Policy::none())
        .no_proxy()
        .timeout(super::TIMEOUT)
        .build()
        .map_err(|_| CloudError::Unavailable)
}

async fn send(
    request: reqwest::RequestBuilder,
) -> Result<(StatusCode, Zeroizing<Vec<u8>>), CloudError> {
    let mut response = request.send().await.map_err(|_| CloudError::Unavailable)?;
    let status = response.status();
    let mut body = Zeroizing::new(Vec::new());
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| CloudError::Unavailable)?
    {
        if body.len() + chunk.len() > MAX_ANSWER {
            return Err(CloudError::Unavailable);
        }
        body.extend_from_slice(&chunk);
    }
    Ok((status, body))
}

/// # Errors
/// As [`start`].
pub fn device_code(status: StatusCode, body: &[u8]) -> Result<DeviceCode, CloudError> {
    if !status.is_success() {
        return Err(refusal(status, body));
    }
    let answer: DeviceAnswer = serde_json::from_slice(body).map_err(|_| CloudError::Unavailable)?;
    Ok(DeviceCode {
        secret: Zeroizing::new(answer.device_code),
        user_code: answer.user_code,
        page: answer.verification_uri_complete,
        interval: answer.interval.max(1),
    })
}

/// # Errors
/// As [`poll`].
pub fn polled(status: StatusCode, body: &[u8]) -> Result<Poll, CloudError> {
    if status.is_success() {
        let answer: TokenAnswer =
            serde_json::from_slice(body).map_err(|_| CloudError::Unavailable)?;
        return Ok(Poll::SignedIn(Tokens {
            access: Zeroizing::new(answer.access_token),
            refresh: Zeroizing::new(answer.refresh_token),
        }));
    }
    match error_code(body).as_deref() {
        Some("authorization_pending") => Ok(Poll::Waiting),
        Some("slow_down") => Ok(Poll::SlowDown),
        _ => Err(refusal(status, body)),
    }
}

/// # Errors
/// As [`usage`].
pub fn figures(status: StatusCode, body: &[u8]) -> Result<serde_json::Value, CloudError> {
    if !status.is_success() {
        return Err(refusal(status, body));
    }
    serde_json::from_slice(body).map_err(|_| CloudError::Unavailable)
}

fn refusal(status: StatusCode, body: &[u8]) -> CloudError {
    if status == StatusCode::UNAUTHORIZED {
        return CloudError::SignedOut;
    }
    match (status, error_code(body).as_deref()) {
        (StatusCode::CONFLICT, Some("not_ready")) => CloudError::NoHub,
        (_, Some("access_denied")) => CloudError::Denied,
        (_, Some("expired_token")) => CloudError::Expired,
        (_, Some("invalid_grant")) => CloudError::SignedOut,
        _ => CloudError::Unavailable,
    }
}

fn error_code(body: &[u8]) -> Option<String> {
    serde_json::from_slice::<ErrorAnswer>(body)
        .ok()
        .map(|answer| match answer.error {
            ErrorCode::Text(code) | ErrorCode::Coded { code } => code,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hm_t68_the_device_flow_waits_slows_down_signs_in_and_names_each_refusal() {
        let pending = br#"{"error":"authorization_pending"}"#;
        assert!(matches!(
            polled(StatusCode::BAD_REQUEST, pending),
            Ok(Poll::Waiting)
        ));
        let slow = br#"{"error":"slow_down"}"#;
        assert!(matches!(
            polled(StatusCode::BAD_REQUEST, slow),
            Ok(Poll::SlowDown)
        ));
        let tokens = br#"{"access_token":"a","refresh_token":"r","user":{}}"#;
        let Ok(Poll::SignedIn(signed)) = polled(StatusCode::OK, tokens) else {
            panic!("signed in");
        };
        assert_eq!(
            (signed.access.as_str(), signed.refresh.as_str()),
            ("a", "r")
        );
        let refused = |code: &str| {
            polled(
                StatusCode::BAD_REQUEST,
                format!(r#"{{"error":"{code}"}}"#).as_bytes(),
            )
            .err()
        };
        assert_eq!(refused("access_denied"), Some(CloudError::Denied));
        assert_eq!(refused("expired_token"), Some(CloudError::Expired));
        assert_eq!(refused("invalid_grant"), Some(CloudError::SignedOut));
        assert_eq!(refused("other"), Some(CloudError::Unavailable));
        let code = br#"{"device_code":"d","user_code":"ABCD-EFGH","verification_uri":"v","verification_uri_complete":"v?c","expires_in":300,"interval":0}"#;
        let started = device_code(StatusCode::OK, code).expect("a code");
        assert_eq!(
            (
                started.user_code.as_str(),
                started.page.as_str(),
                started.interval
            ),
            ("ABCD-EFGH", "v?c", 1)
        );
    }

    #[test]
    fn hm_t68_the_site_answer_is_the_figures_or_a_state_with_no_body() {
        let body = br#"{"version":1}"#;
        assert_eq!(
            figures(StatusCode::OK, body),
            Ok(serde_json::json!({"version": 1}))
        );
        let site = |status: u16, body: &[u8]| {
            figures(StatusCode::from_u16(status).expect("a status"), body).err()
        };
        assert_eq!(
            site(401, br#"{"error":{"code":"unauthorized"}}"#),
            Some(CloudError::SignedOut)
        );
        assert_eq!(
            site(409, br#"{"error":{"code":"not_ready"}}"#),
            Some(CloudError::NoHub)
        );
        for (status, body) in [
            (403, &br#"{"error":{"code":"sign_in_method"}}"#[..]),
            (502, b""),
            (200, b"no"),
        ] {
            assert_eq!(
                site(status, body),
                Some(CloudError::Unavailable),
                "{status}"
            );
        }
    }
}
