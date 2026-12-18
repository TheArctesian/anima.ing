//! The web view can be suspended. Read native fixes while consent and enrollment hold.
mod delivery;

use super::{Duration, Manager, Uuid, Webview, credential, send, tokens};
use chrono::Utc;
use daemon_core::wire::LocationReport;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri_plugin_runner::Runner;

static GENERATION: AtomicU64 = AtomicU64::new(0);
static LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const WITHDRAWAL: &str = "ing.anima.mobile.withdrawal";

pub(super) async fn native(
    webview: &Webview,
    action: &str,
) -> Result<serde_json::Value, &'static str> {
    webview.state::<Runner<tauri::Wry>>().location(action).await
}

async fn enrolled(webview: &Webview, origin: &str, device: Uuid) -> bool {
    let Some(account) = tokens::reporting_link(webview, origin).await else {
        return false;
    };
    credential(webview, &account)
        .await
        .is_some_and(|e| e.device == device && e.expires_at > Utc::now())
}

// Only the time of an unsent withdrawal survives termination. Scope it by
// device so a changed loopback port cannot redirect it to another enrollment.
pub(super) async fn pending(webview: &Webview, device: Uuid) -> Option<LocationReport> {
    let stamp = tokens::store(webview)
        .read(WITHDRAWAL, &device.to_string())
        .await
        .ok()??;
    delivery::withdrawal(&stamp, Utc::now())
}

pub(super) async fn acknowledge(webview: &Webview, device: Uuid, report: LocationReport) {
    let _guard = LOCK.lock().await;
    if pending(webview, device).await == Some(report)
        && tokens::store(webview)
            .clear(WITHDRAWAL, &device.to_string())
            .await
            .is_err()
    {
        // An identical withdrawal is idempotent. The next push retries cleanup.
        eprintln!("Could not clear the acknowledged location withdrawal");
    }
}

async fn withdraw(webview: &Webview, origin: &str, device: Uuid) -> Result<(), &'static str> {
    let stamp = Utc::now().timestamp_millis().to_string();
    let report = delivery::withdrawal(&stamp, Utc::now()).ok_or("Invalid withdrawal time")?;
    let saved = tokens::store(webview)
        .write(WITHDRAWAL, &device.to_string(), &stamp)
        .await;
    if send(webview, origin, Some((device, report)))
        .await
        .is_some()
    {
        if saved.is_ok() {
            tokens::store(webview)
                .clear(WITHDRAWAL, &device.to_string())
                .await
                .map_err(|_| "Could not clear location withdrawal")?;
        }
        return Ok(());
    }
    if saved.is_err() {
        // The iOS keychain can be locked when permission is revoked. Keep only
        // the withdrawal timestamp in memory until it can be saved or expires.
        tauri::async_runtime::spawn(retry_withdrawal(
            webview.clone(),
            device,
            stamp,
            GENERATION.load(Ordering::SeqCst),
        ));
    }
    Ok(())
}

async fn retry_withdrawal(webview: Webview, device: Uuid, stamp: String, revision: u64) {
    loop {
        tokio::time::sleep(Duration::from_secs(15)).await;
        let _guard = LOCK.lock().await;
        if GENERATION.load(Ordering::SeqCst) != revision
            || delivery::withdrawal(&stamp, Utc::now()).is_none()
            || tokens::store(&webview)
                .write(WITHDRAWAL, &device.to_string(), &stamp)
                .await
                .is_ok()
        {
            return;
        }
    }
}

pub(super) async fn stop_disabled(webview: &Webview) {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    if native(webview, "stop").await.is_err() {
        eprintln!("Could not stop disabled location session");
    }
}

pub(super) async fn sharing(
    webview: Webview,
    origin: String,
    device: Uuid,
    enabled: bool,
) -> Result<(), &'static str> {
    let requested = GENERATION.load(Ordering::SeqCst);
    // Refresh policy before acquiring LOCK. A pending withdrawal also needs it to acknowledge.
    if enabled && send(&webview, &origin, None).await.is_none() {
        return Err("Location policy unavailable");
    }
    let _guard = LOCK.lock().await;
    if enabled && !enrolled(&webview, &origin, device).await {
        return Err("Device link unavailable");
    }
    let revision = if enabled {
        GENERATION
            .compare_exchange(
                requested,
                requested.wrapping_add(1),
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .map_err(|_| "Location request cancelled")?
            .wrapping_add(1)
    } else {
        GENERATION.fetch_add(1, Ordering::SeqCst).wrapping_add(1)
    };
    let stopped = native(&webview, "stop").await;
    if !enabled {
        withdraw(&webview, &origin, device).await?;
        return stopped.map(|_| ());
    }
    stopped?;
    let account = tokens::reporting_link(&webview, &origin)
        .await
        .ok_or("Device link unavailable")?;
    let policy = super::ESTIMATE.lock().ok().and_then(|state| {
        let (link, id, _, grant) = state.as_ref()?;
        (*link == account && *id == device).then_some(grant.enabled)?
    });
    match policy {
        Some(true) => (),
        Some(false) => return Err("Automatic location disabled"),
        None => return Err("Location policy unavailable"),
    }
    if let Err(error) = native(&webview, "start").await {
        withdraw(&webview, &origin, device).await?;
        return Err(error);
    }
    if GENERATION.load(Ordering::SeqCst) != revision {
        native(&webview, "stop").await?;
        return Err("Location policy changed");
    }
    tauri::async_runtime::spawn(report(webview, origin, device, revision));
    Ok(())
}

async fn downgrade(webview: &Webview, origin: &str, device: Uuid, revision: u64) {
    let _guard = LOCK.lock().await;
    if GENERATION.load(Ordering::SeqCst) == revision
        && withdraw(webview, origin, device).await.is_err()
    {
        eprintln!("Could not queue precise location withdrawal");
    }
}

fn read_delay(acknowledged: bool) -> Duration {
    // Android reads immediately. iOS holds the read until movement or its heartbeat.
    Duration::from_secs(if cfg!(target_os = "ios") {
        1
    } else if acknowledged {
        20
    } else {
        5
    })
}

async fn report(webview: Webview, origin: String, device: Uuid, revision: u64) {
    let current = || GENERATION.load(Ordering::SeqCst) == revision;
    let mut last = None;
    let mut unavailable = None;
    while current() {
        tokio::time::sleep(read_delay(last.is_some())).await;
        if !current() {
            return;
        }
        let Ok(reading) = native(&webview, "read").await else {
            break;
        };
        if !current() {
            return;
        }
        if reading["locked"] == true {
            unavailable = None;
            continue;
        }
        if reading["withdraw"] == true {
            downgrade(&webview, &origin, device, revision).await;
            last = None;
            continue;
        }
        if !enrolled(&webview, &origin, device).await {
            // A restarting link can be transient. Don't send
            // while unavailable or allow an orphaned native session to run forever.
            if unavailable
                .get_or_insert_with(std::time::Instant::now)
                .elapsed()
                >= Duration::from_secs(300)
            {
                break;
            }
            continue;
        }
        unavailable = None;
        if let Some(sample) = delivery::position(&reading, last, Utc::now())
            && current()
            && send(&webview, &origin, Some((device, sample)))
                .await
                .is_some()
        {
            last = Some(sample);
        }
    }
    let _guard = LOCK.lock().await;
    if current() {
        if native(&webview, "stop").await.is_err() {
            eprintln!("Could not stop native location sharing");
        }
        if withdraw(&webview, &origin, device).await.is_err() {
            eprintln!("Could not queue location withdrawal");
        }
    }
}
