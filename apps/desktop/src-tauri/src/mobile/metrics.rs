//! Foreground mobile reporting through the active link and the hub's device-scoped daemon API.

mod discovery;
mod location;
mod readings;
mod signing;

#[cfg(target_os = "android")]
mod announcement;

#[cfg(target_os = "android")]
static ANNOUNCED: std::sync::Mutex<Option<announcement::Announcement>> =
    std::sync::Mutex::new(None);

use std::time::Duration;

use daemon_core::wire::{EnrolRequest, Enrolled, EnrolmentCode};
use reqwest::{Client, RequestBuilder};
use tauri::{Manager, Webview};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::tokens;

type Estimates = (String, Uuid, anima_location::Estimate, discovery::Discovery);
static PUSH: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static ESTIMATE: std::sync::Mutex<Option<Estimates>> = std::sync::Mutex::new(None);

async fn response_body(mut response: reqwest::Response) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if body.len() + chunk.len() > 65536 {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    Some(body)
}

const SCOPE: &str = "ing.anima.mobile.metrics";

fn post(account: &str, origin: &str, action: &str) -> Option<RequestBuilder> {
    let socket = crate::phone_link::metrics_socket(origin, account)?;
    let client = Client::builder()
        .unix_socket(socket)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()
        .ok()?;
    Some(client.post(format!("http://localhost/daemon/v1/{action}")))
}

async fn credential(webview: &Webview, account: &str) -> Option<signing::Credential> {
    let value = Zeroizing::new(tokens::store(webview).read(SCOPE, account).await.ok()??);
    serde_json::from_str(&value).ok()
}

#[tauri::command]
pub async fn mobile_metrics_enrolled(
    webview: Webview,
    origin: String,
    device: Uuid,
) -> Result<bool, &'static str> {
    let account = tokens::reporting_link(&webview, &origin)
        .await
        .ok_or("no signed-in device link")?;
    crate::phone_link::metrics_socket(&origin, &account).ok_or("metrics link is unavailable")?;
    Ok(credential(&webview, &account)
        .await
        .is_some_and(|stored| stored.device == device && stored.expires_at > chrono::Utc::now()))
}

#[tauri::command]
pub async fn mobile_metrics_enrol(
    webview: Webview,
    origin: String,
    device: Uuid,
    code: String,
) -> Result<(), &'static str> {
    let code = Zeroizing::new(code);
    let code = EnrolmentCode::parse(&code).ok_or("invalid enrolment code")?;
    let account = tokens::reporting_link(&webview, &origin)
        .await
        .ok_or("no signed-in device link")?;
    let key = daemon_core::device_key::FileKey::generate().ok_or("device key unavailable")?;
    let offer = signing::offer(&key, &code).ok_or("device proof unavailable")?;
    let enrolled: Enrolled = post(&account, &origin, "enrol")
        .ok_or("device link changed")?
        .json(&EnrolRequest {
            code,
            key: Some(offer),
        })
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| "hub refused metrics enrolment")?
        .json()
        .await
        .map_err(|_| "hub did not return a reporting credential")?;
    if enrolled.device != device {
        return Err("hub enrolled a different device");
    }
    #[cfg(target_os = "android")]
    if let Ok(mut last) = ANNOUNCED.lock() {
        *last = None;
    }
    #[cfg(target_os = "android")]
    super::runner::stop(webview.app_handle()).await;
    let enrolled = signing::Credential::new(enrolled, &key);
    if let Ok(mut state) = ESTIMATE.lock() {
        *state = None;
    }
    let stored = Zeroizing::new(
        serde_json::to_string(&enrolled).map_err(|_| "could not encode reporting credential")?,
    );
    tokens::store(&webview)
        .write(SCOPE, &account, &stored)
        .await
        .map_err(|_| "could not keep reporting credential")
}

#[tauri::command]
pub async fn mobile_metrics_push(
    webview: Webview,
    origin: String,
    location: Option<(Uuid, daemon_core::wire::LocationReport)>,
    sharing: Option<(Uuid, bool)>,
) -> Result<(), &'static str> {
    if let Some((device, enabled)) = sharing {
        return location::sharing(webview, origin, device, enabled).await;
    }
    send(&webview, &origin, location)
        .await
        .ok_or("could not report device readings")
}

async fn send(
    webview: &Webview,
    origin: &str,
    location: Option<(Uuid, daemon_core::wire::LocationReport)>,
) -> Option<()> {
    let turn = PUSH.lock().await;
    let account = tokens::reporting_link(webview, origin).await?;
    let enrolled = credential(webview, &account).await?;
    let withdrawal = if location.is_none() {
        location::pending(webview, enrolled.device).await
    } else {
        None
    };
    let now = chrono::Utc::now();
    let path = webview.path().app_local_data_dir().ok()?;
    let mut sample = readings::batch(enrolled.device, now, &path)?;
    if let Some((device, report)) = location {
        if enrolled.device != device || !report.valid(now) {
            return None;
        }
        sample.location = Some(report);
    } else if withdrawal.is_some() {
        sample.location = withdrawal;
    } else if let Ok(state) = ESTIMATE.lock()
        && let Some((link, id, estimate, _)) = state.as_ref()
        && *id == enrolled.device
        && link == &account
    {
        sample.location = estimate.report(now);
    }
    #[cfg(target_os = "android")]
    {
        let runner = webview.state::<tauri_plugin_runner::Runner<tauri::Wry>>();
        if let Ok(Ok(report)) = tokio::time::timeout(Duration::from_secs(3), runner.read()).await {
            sample.report_android(std::env::consts::ARCH, report);
        }
        if let Ok(last) = ANNOUNCED.lock()
            && let Some(last) = last.as_ref()
        {
            last.prepare(&mut sample, std::time::Instant::now());
        }
    }
    if let Ok(state) = ESTIMATE.lock()
        && let Some((link, id, _, witness)) = state.as_ref()
        && *id == enrolled.device
        && link == &account
    {
        sample.location_network = witness.report(now);
    }
    let request = post(&account, origin, "push")?
        .header("x-anima-estimate", "1")
        .bearer_auth(enrolled.token.expose());
    let response = enrolled
        .push(request, serde_json::to_vec(&sample).ok()?, now)?
        .send()
        .await
        .ok()?;
    #[cfg(target_os = "android")]
    if matches!(response.status().as_u16(), 401 | 403) {
        super::runner::stop(webview.app_handle()).await;
    }
    let status = response.status();
    let body = response_body(response).await.unwrap_or_default();
    #[cfg(target_os = "android")]
    if let Some(done) = announcement::Announcement::finished(
        &sample,
        status.as_u16(),
        &body,
        std::time::Instant::now(),
    ) && let Ok(mut last) = ANNOUNCED.lock()
    {
        *last = Some(done);
    }
    if !status.is_success() {
        return None;
    }
    let reply = if body.is_empty() && status.as_u16() == 204 {
        daemon_core::wire::PushAccepted::default()
    } else {
        serde_json::from_slice::<daemon_core::wire::PushAccepted>(&body).ok()?
    };
    if tokens::reporting_link(webview, origin).await.as_ref() != Some(&account)
        || credential(webview, &account).await?.device != enrolled.device
    {
        return None;
    }
    apply_policy(webview, account, enrolled.device, &reply, now);
    if reply.location_enabled == Some(false) {
        location::stop_disabled(webview).await;
    }
    drop(turn);
    if reply.retry_location == Some(true) {
        return None;
    }
    if let Some(report) = withdrawal {
        location::acknowledge(webview, enrolled.device, report).await;
    }
    Some(())
}

fn apply_policy(
    webview: &Webview,
    account: String,
    device: Uuid,
    reply: &daemon_core::wire::PushAccepted,
    now: chrono::DateTime<chrono::Utc>,
) {
    if let Ok(mut state) = ESTIMATE.lock() {
        if !state
            .as_ref()
            .is_some_and(|(link, id, _, _)| *id == device && link == &account)
        {
            *state = Some((
                account,
                device,
                anima_location::Estimate::default(),
                discovery::Discovery::default(),
            ));
        }
        if let Some((_, _, estimate, witness)) = state.as_mut() {
            estimate.follow(reply.request_estimate, now);
            witness.follow(webview, reply, now);
        }
    }
}

/// A start requires a fresh acknowledgement from this device's hub. Neither
/// the socket path nor the identity is supplied by the webview.
#[cfg(target_os = "android")]
pub(super) async fn workload_start(
    webview: &Webview,
    origin: &str,
    action: &str,
) -> Option<serde_json::Value> {
    let account = tokens::reporting_link(webview, origin).await?;
    let enrolled = credential(webview, &account).await?;
    if enrolled.expires_at <= chrono::Utc::now() {
        return None;
    }
    if matches!(action, "apps" | "stop-linux") {
        return Some(serde_json::json!({"action":action,"device":enrolled.device}));
    }
    send(webview, origin, None).await?;
    if tokens::reporting_link(webview, origin).await? != account
        || credential(webview, &account).await?.device != enrolled.device
    {
        return None;
    }
    let socket = crate::phone_link::metrics_socket(origin, &account)?;
    let name = socket.file_name()?.to_str()?.strip_prefix("metrics-")?;
    Some(serde_json::json!({
        "action":action,
        "socket":socket.with_file_name(format!("work-{name}")),
        "device":enrolled.device,
        "expires":enrolled.expires_at.timestamp_millis()
    }))
}
