//! The web view can be suspended. Sample from the native location session, rechecking the link each time.
use super::{Duration, Manager, Uuid, Webview, credential, send, tokens};
use chrono::{DateTime, Utc};
use daemon_core::wire::{LocationFix, LocationReport, LocationSource};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri_plugin_runner::Runner;

static GENERATION: AtomicU64 = AtomicU64::new(0);
static LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn native(webview: &Webview, action: &str) -> Result<serde_json::Value, &'static str> {
    webview.state::<Runner<tauri::Wry>>().location(action).await
}

fn position(data: &serde_json::Value) -> Option<LocationReport> {
    let report = LocationReport {
        at: DateTime::from_timestamp_millis(data["time"].as_i64()?)?,
        fix: Some(LocationFix {
            source: LocationSource::System,
            latitude: data["latitude"].as_f64()?,
            longitude: data["longitude"].as_f64()?,
            accuracy: data["accuracy"].as_f64()?,
        }),
    };
    report.valid(Utc::now()).then_some(report)
}

async fn enrolled(webview: &Webview, origin: &str, device: Uuid) -> bool {
    let Some(account) = tokens::reporting_link(webview, origin).await else {
        return false;
    };
    credential(webview, &account)
        .await
        .is_some_and(|e| e.device == device && e.expires_at > Utc::now())
}

pub(super) async fn sharing(
    webview: Webview,
    origin: String,
    device: Uuid,
    enabled: bool,
) -> Result<(), &'static str> {
    let _guard = LOCK.lock().await;
    if enabled && !enrolled(&webview, &origin, device).await {
        return Err("Device link unavailable");
    }
    let revision = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    native(&webview, "stop").await?;
    if enabled {
        native(&webview, "start").await?;
        tauri::async_runtime::spawn(report(webview, origin, device, revision));
    } else {
        let withdrawal = LocationReport {
            at: Utc::now(),
            fix: None,
        };
        let _ = send(&webview, &origin, Some((device, withdrawal))).await;
    }
    Ok(())
}

async fn report(webview: Webview, origin: String, device: Uuid, revision: u64) {
    let current = || GENERATION.load(Ordering::SeqCst) == revision;
    let mut last = None;
    while current() {
        tokio::time::sleep(Duration::from_secs(if last.is_some() { 60 } else { 5 })).await;
        if !current() || !enrolled(&webview, &origin, device).await {
            break;
        }
        let Ok(data) = native(&webview, "read").await else {
            break;
        };
        if let Some(sample) = position(&data)
            && last != Some(sample.at)
            && current()
            && send(&webview, &origin, Some((device, sample)))
                .await
                .is_some()
        {
            last = Some(sample.at);
        }
    }
    let _guard = LOCK.lock().await;
    if current() {
        let _ = native(&webview, "stop").await;
    }
}
