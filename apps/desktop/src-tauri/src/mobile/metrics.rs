//! Foreground mobile reporting through the active link and the hub's device-scoped daemon API.

mod readings;

// K8 inventory replaces the entire tool list. Only announce it on the first accepted
// push for this enrollment and then daily. Power and thermal readings remain live.
#[cfg(target_os = "android")]
static ANNOUNCED: std::sync::Mutex<Option<(Uuid, std::time::Instant)>> =
    std::sync::Mutex::new(None);

use std::time::Duration;

use daemon_core::wire::{EnrolRequest, Enrolled, EnrolmentCode};
use reqwest::{Client, RequestBuilder};
use tauri::{Manager, Webview};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::tokens;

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

async fn credential(webview: &Webview, account: &str) -> Option<Enrolled> {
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
    let enrolled: Enrolled = post(&account, &origin, "enrol")
        .ok_or("device link changed")?
        .json(&EnrolRequest { code, key: None })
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
    super::runner::stop(webview.app_handle()).await;
    let stored = Zeroizing::new(
        serde_json::to_string(&enrolled).map_err(|_| "could not encode reporting credential")?,
    );
    tokens::store(&webview)
        .write(SCOPE, &account, &stored)
        .await
        .map_err(|_| "could not keep reporting credential")
}

#[tauri::command]
pub async fn mobile_metrics_push(webview: Webview, origin: String) -> Result<(), &'static str> {
    send(&webview, &origin)
        .await
        .ok_or("could not report device readings")
}

async fn send(webview: &Webview, origin: &str) -> Option<()> {
    let account = tokens::reporting_link(webview, origin).await?;
    let enrolled = credential(webview, &account).await?;
    let now = chrono::Utc::now();
    let path = webview.path().app_local_data_dir().ok()?;
    let sample = readings::batch(enrolled.device, now, &path)?;
    #[cfg(target_os = "android")]
    let sample = {
        let mut sample = sample;
        let runner = webview.state::<tauri_plugin_runner::Runner<tauri::Wry>>();
        if let Ok(Ok(report)) = tokio::time::timeout(Duration::from_secs(3), runner.read()).await {
            sample.report_android(std::env::consts::ARCH, report);
        }
        if let Ok(last) = ANNOUNCED.lock()
            && last.is_some_and(|(id, at)| {
                id == enrolled.device && at.elapsed() < Duration::from_hours(24)
            })
        {
            sample.inventory = None;
        }
        sample
    };
    let response = post(&account, origin, "push")?
        .bearer_auth(enrolled.token.expose())
        .json(&sample)
        .send()
        .await
        .ok()?;
    if matches!(response.status().as_u16(), 401 | 403) {
        super::runner::stop(webview.app_handle()).await;
    }
    if !response.status().is_success() {
        return None;
    }
    #[cfg(target_os = "android")]
    if sample.inventory.is_some()
        && let Ok(mut last) = ANNOUNCED.lock()
    {
        *last = Some((sample.device, std::time::Instant::now()));
    }
    Some(())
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
    send(webview, origin).await?;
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

/// Consent is limited to the enrolled device, current link and foreground session.
#[cfg(target_os = "ios")]
#[tauri::command]
pub async fn ios_jobs(
    webview: Webview,
    origin: String,
    action: String,
    device: Option<Uuid>,
) -> Result<bool, &'static str> {
    use crate::phone_link::jobs;
    let empty = std::path::Path::new("");
    match action.as_str() {
        "stop" => return Ok(jobs(empty, 0)),
        "status" => return Ok(jobs(empty, -1)),
        "start" => {}
        _ => return Err("Unknown job control"),
    }
    let denied = "Connect to the enrolled hub before enabling jobs.";
    let account = tokens::reporting_link(&webview, &origin)
        .await
        .ok_or(denied)?;
    let socket = crate::phone_link::metrics_socket(&origin, &account).ok_or(denied)?;
    send(&webview, &origin).await.ok_or(denied)?;
    let stored = credential(&webview, &account).await.ok_or(denied)?;
    if Some(stored.device) != device
        || stored.expires_at <= chrono::Utc::now()
        || tokens::reporting_link(&webview, &origin).await.as_ref() != Some(&account)
    {
        return Err(denied);
    }
    Ok(jobs(&socket, stored.expires_at.timestamp_millis()))
}
