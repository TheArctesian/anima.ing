//! One local exit process. Dropping stdin stops it even when the app exits.
mod peer;
mod release;
mod routing;
mod session;
use std::{process::Stdio, time::Duration};

use serde::{Deserialize, Serialize};
use tauri::{Manager, Runtime, Webview};
use tokio::{
    io::AsyncWriteExt,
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
}

#[derive(Default)]
pub struct Exit(Mutex<Option<session::Session>>);

#[derive(Serialize)]
pub struct Status {
    action: Action,
    value: String,
    options: Option<Options>,
    traffic: Option<peer::Traffic>,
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
        || old.bypass != options.bypass
        || old.kill_switch != options.kill_switch
        || (retry
            && (old.target != options.target || matches!(status(current).action, Action::Connect)))
    {
        return Err(LinkError::Busy);
    }
    Ok(())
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
    let mut current = exit.0.lock().await;
    match action {
        Action::Stop => {
            if let Some(running) = current.take() {
                running.stop().await?;
            }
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
            validate(current.as_ref(), &options, retry)?;
            if let Some(running) = current.as_mut()
                && !running.worker.is_finished()
            {
                running.replace(peer, options).await?;
            } else {
                *current = Some(session::Session::start(peer, options).await?);
            }
        }
        Action::Status => (),
        Action::Blocked | Action::Lost => return Err(LinkError::Failed),
    }
    Ok(status(current.as_ref()))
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
    let input = Zeroizing::new(
        release::prepare(&webview, &input)
            .await
            .ok_or("No verified Linux Link release for this app. No order placed.")?,
    );
    let program = crate::carried::program(PROGRAM).ok_or("Anima Link is missing.")?;
    let folder = folders()
        .map_err(|_| "No application folder.")?
        .device
        .with_file_name("exit-orders");
    let mut child = Command::new(program)
        .env_clear()
        .envs(environment(|key| std::env::var_os(key)))
        .args(["vultr", "-state"])
        .arg(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "Cannot start Anima Link.")?;
    let mut stdin = child.stdin.take().ok_or("Missing input pipe.")?;
    stdin
        .write_all(input.as_bytes())
        .await
        .map_err(|_| "Cannot send order.")?;
    drop(stdin);
    let output = timeout(Duration::from_secs(60), child.wait_with_output())
        .await
        .map_err(|_| "Timed out. Check the order before retrying.")?
        .map_err(|_| "Cannot read provider reply.")?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(message
            .trim()
            .strip_prefix("anima-link: ")
            .unwrap_or("Check the order in Vultr.")
            .to_owned());
    }
    serde_json::from_slice(&output.stdout).map_err(|_| "Invalid provider reply.".to_owned())
}
