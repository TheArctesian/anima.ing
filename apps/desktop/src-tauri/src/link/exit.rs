//! One local exit process. Dropping stdin stops it even when the app exits.
mod adapter;
mod credentials;
#[cfg(unix)]
mod install;
mod peer;
mod release;
mod routing;
mod session;
use std::{
    process::Stdio,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{Manager, Runtime, Webview};
use tokio::{
    process::{Child, Command},
    sync::Mutex,
    time::timeout,
};
use zeroize::Zeroizing;

use super::{LinkError, PROGRAM, environment, folders, from_main};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Connect,
    Retry,
    Blocked,
    Lost,
    Status,
    Stop,
    Notify,
    Measure,
    Wifi,
    Diagnostics,
}

/// Who asked for a connection. The app starts one after a pause, at startup, on Wi-Fi and for a rental.
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartedBy {
    Operator,
    #[default]
    App,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    node: String,
    target: String,
    caller: String,
    hub: String,
    session: String,
    kill_switch: bool,
    auto_reconnect: bool,
    public_ip: bool,
    bypass: Vec<String>,
    #[serde(default)]
    dns: String,
    #[serde(default)]
    apps: Vec<String>,
    // Never sent back: a later connection copies the options of this one.
    #[serde(default, skip_serializing)]
    started_by: StartedBy,
}

#[derive(Default)]
pub struct Exit(Mutex<Option<session::Session>>, AtomicU64);

impl Exit {
    pub fn active(&self) -> bool {
        self.0.try_lock().map_or(true, |s| s.is_some())
    }
}

#[derive(Serialize)]
pub struct Status {
    action: Action,
    value: String,
    options: Option<Options>,
    traffic: Option<peer::Traffic>,
}

async fn stop(current: &mut Option<session::Session>) -> Result<(), LinkError> {
    if let Some(running) = current.take() {
        running.stop().await?;
    }
    if !matches!(adapter::control("stop").await?.as_str(), "idle" | "absent") {
        return Err(LinkError::Busy);
    }
    Ok(())
}

// Recovery must also work when blocked routes prevent loading the sign-in screen.
pub fn disconnect(app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        let exit = app.state::<Exit>();
        exit.1.fetch_add(1, Ordering::SeqCst);
        let mut current = exit.0.lock().await;
        if stop(&mut current).await.is_err() {
            use tauri_plugin_dialog::DialogExt as _;
            app.dialog()
                .message("Anima could not release VPN routes. Check the routing service.")
                .show(|_| {});
        }
    });
}

fn status(current: Option<&session::Session>) -> Status {
    let Some(session) = current else {
        return Status {
            action: Action::Stop,
            value: String::new(),
            options: None,
            traffic: None,
        };
    };
    let traffic = session.samples.borrow().clone();
    let action = if session.worker.is_finished() {
        Action::Lost
    } else if traffic.is_some() {
        Action::Connect
    } else if session.options.kill_switch {
        Action::Blocked
    } else {
        Action::Lost
    };
    Status {
        action,
        value: session.options.node.clone(),
        options: Some(session.options.clone()),
        traffic,
    }
}

fn validate(
    current: Option<&session::Session>,
    options: &Options,
    retry: bool,
) -> Result<(), LinkError> {
    if options.target.is_empty() || options.caller.is_empty() || options.hub.is_empty() {
        return Err(LinkError::Failed);
    }
    let Some(active) = current else {
        return if options.session.is_empty() && !retry {
            Ok(())
        } else {
            Err(LinkError::Busy)
        };
    };
    let old = &active.options;
    if old.session != options.session
        || old.hub != options.hub
        || old.caller != options.caller
        || old.dns != options.dns
        || old.apps != options.apps
        || old.bypass != options.bypass
        || old.kill_switch != options.kill_switch
        || (retry
            && (old.target != options.target || matches!(status(current).action, Action::Connect)))
    {
        return Err(LinkError::Busy);
    }
    Ok(())
}

fn alert<R: Runtime>(webview: &Webview<R>, value: &str) -> Result<(), LinkError> {
    use tauri_plugin_notification::NotificationExt as _;
    if value.len() > 120 || value.chars().any(char::is_control) {
        return Err(LinkError::Failed);
    }
    webview
        .app_handle()
        .notification()
        .builder()
        .title("System VPN")
        .body(value)
        .show()
        .map_err(|_| LinkError::Failed)
}

async fn inspect(action: Action) -> Result<Status, LinkError> {
    let mut result = status(None);
    result.value = if matches!(action, Action::Wifi) {
        routing::wifi().await.unwrap_or_default()
    } else {
        format!(
            "Service {} · adapter {}",
            adapter::control("status").await?,
            if routing::routed().await {
                "up"
            } else {
                "down"
            }
        )
    };
    Ok(result)
}

#[tauri::command]
pub async fn link_exit<R: Runtime>(
    webview: Webview<R>,
    action: Action,
    value: Option<String>,
    options: Option<Options>,
) -> Result<Status, LinkError> {
    from_main(webview.label())?;
    let exit = webview.state::<Exit>();
    let ticket = exit.1.load(Ordering::SeqCst);
    let mut current = exit.0.lock().await;
    match action {
        Action::Stop => {
            exit.1.fetch_add(1, Ordering::SeqCst);
            stop(&mut current).await?;
        }
        Action::Connect | Action::Retry => {
            let options = options.ok_or(LinkError::Failed)?;
            let retry = matches!(action, Action::Retry);
            validate(current.as_ref(), &options, retry)?;
            drop(current);
            let input = Zeroizing::new(value.ok_or(LinkError::Failed)?);
            let peer = timeout(
                Duration::from_secs(35),
                peer::Peer::start(&input, options.public_ip),
            )
            .await
            .map_err(|_| LinkError::NoAnswer)??;
            current = exit.0.lock().await;
            if exit.1.load(Ordering::SeqCst) != ticket {
                return Err(LinkError::Busy);
            }
            validate(current.as_ref(), &options, retry)?;
            if let Some(running) = current.as_mut()
                && !running.worker.is_finished()
            {
                running.replace(peer, options).await?;
            } else {
                *current = Some(session::Session::start(peer, options).await?);
            }
        }
        Action::Measure => {
            if current.is_some() {
                return Err(LinkError::Busy);
            }
            drop(current);
            return peer::measure(Zeroizing::new(value.ok_or(LinkError::Failed)?)).await;
        }
        Action::Notify => alert(&webview, value.as_deref().unwrap_or_default())?,
        Action::Wifi | Action::Diagnostics => return inspect(action).await,
        Action::Status => (),
        Action::Blocked | Action::Lost => return Err(LinkError::Failed),
    }
    let mut report = status(current.as_ref());
    if current.is_none() && adapter::control("status").await? == "blocked" {
        report.action = Action::Blocked;
        report.value = "Previous VPN session".into();
    }
    Ok(report)
}

#[tauri::command]
pub async fn exit_cloud<R: Runtime>(
    webview: Webview<R>,
    request: String,
) -> Result<serde_json::Value, String> {
    from_main(webview.label()).map_err(|_| "Only the main window can manage exits.")?;
    let input = Zeroizing::new(request);
    if input.len() > 16384 {
        return Err("Request too large.".into());
    }
    let input = match credentials::prepare(&input).await? {
        credentials::Resulting::Reply(reply) => return Ok(reply),
        credentials::Resulting::Order(text) => text,
    };
    let input = Zeroizing::new(
        release::prepare(&webview, &input)
            .await
            .ok_or("No verified Linux Link release for this app. No order placed.")?,
    );
    credentials::run(&input).await
}
