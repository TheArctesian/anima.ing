//! One native session for the main view. A late sample cannot race a stop or hub change.
use super::{DaemonError, enrolled_device, send};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{LocationFix, LocationReport, LocationSource};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{Runtime, Webview, async_runtime::JoinHandle, ipc::Channel};
use tokio::{
    sync::Notify,
    time::{sleep, timeout},
};
use uuid::Uuid;

#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod platform;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

struct Active {
    session: Uuid,
    wake: Arc<Notify>,
    task: JoinHandle<()>,
}

static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

pub(super) struct Target {
    pub origin: String,
    pub device: Uuid,
    pub session: Uuid,
    pub stream: Channel<State>,
}

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum State {
    Sent(f64),
    Denied,
    Unavailable,
    Disconnected,
    Enrollment,
    Disabled,
}

fn observation(at: DateTime<Utc>, latitude: f64, longitude: f64, accuracy: f64) -> LocationReport {
    LocationReport {
        at,
        fix: Some(LocationFix {
            source: LocationSource::System,
            latitude,
            longitude,
            accuracy,
        }),
    }
}

fn fresh(report: &LocationReport, now: DateTime<Utc>) -> bool {
    report.valid(now)
        && now - report.at <= TimeDelta::seconds(30)
        && report.at - now <= TimeDelta::seconds(5)
}

pub(super) fn signal(session: Uuid, stop: bool) -> Result<(), DaemonError> {
    let mut active = ACTIVE.lock().map_err(|_| DaemonError::Unavailable)?;
    if let Some(current) = active.as_ref().filter(|a| a.session == session) {
        if stop {
            current.task.abort();
            *active = None;
        } else {
            current.wake.notify_one();
        }
    }
    Ok(())
}

pub(super) fn start<R: Runtime>(
    view: Webview<R>,
    target: Target,
    ask: bool,
) -> Result<(), DaemonError> {
    let mut active = ACTIVE.lock().map_err(|_| DaemonError::Unavailable)?;
    if let Some(old) = active.take() {
        old.task.abort();
    }
    let wake = Arc::new(Notify::new());
    let session = target.session;
    let task = tauri::async_runtime::spawn(run(view, target, ask, wake.clone()));
    *active = Some(Active {
        session,
        wake,
        task,
    });
    Ok(())
}

impl Target {
    fn home(&self) -> Option<std::path::PathBuf> {
        let home = crate::link::daemon_home()?;
        (enrolled_device(&home, &self.origin).ok()? == self.device).then_some(home)
    }

    fn publish(&self, result: Result<LocationReport, State>) -> Option<State> {
        let active = ACTIVE.lock().ok()?;
        active.as_ref().filter(|a| a.session == self.session)?;
        let Some(home) = self.home() else {
            return Some(State::Enrollment);
        };
        let now = Utc::now();
        let report = match result {
            Ok(report) if fresh(&report, now) => report,
            Ok(_) => return Some(State::Unavailable),
            Err(State::Denied) => LocationReport { at: now, fix: None },
            Err(state) => return Some(state),
        };
        let sent = send(&home, self.device, report).is_ok();
        Some(match report.fix {
            None => State::Denied,
            Some(fix) if sent => State::Sent(fix.accuracy),
            Some(_) => State::Disconnected,
        })
    }
}

async fn run<R: Runtime>(view: Webview<R>, target: Target, mut ask: bool, wake: Arc<Notify>) {
    let mut source = platform::Source::default();
    loop {
        let sample = if let Some(home) = target.home() {
            if std::fs::read(home.join("map-disabled"))
                .is_ok_and(|bytes| bytes == target.device.as_bytes())
            {
                if target.stream.send(State::Disabled).is_err() {
                    return;
                }
                return;
            }
            timeout(Duration::from_secs(30), source.sample(&view, ask))
                .await
                .unwrap_or(Err(State::Unavailable))
        } else {
            Err(State::Enrollment)
        };
        ask = false;
        let Some(state) = target.publish(sample) else {
            return;
        };
        if target.stream.send(state).is_err() || matches!(state, State::Denied | State::Enrollment)
        {
            return;
        }
        let last = Utc::now();
        let next = sleep(Duration::from_secs(60));
        tokio::pin!(next);
        loop {
            tokio::select! {
                () = &mut next => break,
                () = wake.notified() => {
                    if Utc::now() - last >= TimeDelta::seconds(30) { break; }
                }
            }
        }
    }
}
