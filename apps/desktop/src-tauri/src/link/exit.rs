//! One local exit process. Dropping stdin stops it even when the app exits.
use std::{process::Stdio, time::Duration};

use serde::{Deserialize, Serialize};
use tauri::{Runtime, State, Webview};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, Command},
    sync::Mutex,
    time::timeout,
};
use zeroize::Zeroizing;

use super::{LinkError, PROGRAM, environment, folders, from_main};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Offer,
    Connect,
    Status,
    Stop,
}

#[derive(Default)]
pub struct Exit(Mutex<Option<Running>>);

struct Running {
    child: Child,
    action: Action,
    ready: Zeroizing<String>,
}

#[derive(Serialize)]
pub struct Status {
    action: Action,
    value: String,
}

impl Running {
    async fn start(action: Action, value: &str) -> Result<Self, LinkError> {
        if value.is_empty() || value.len() > 16000 || value.contains(['\r', '\n']) {
            return Err(LinkError::Failed);
        }
        let mut command =
            Command::new(crate::carried::program(PROGRAM).ok_or(LinkError::NotCarried)?);
        command
            .env_clear()
            .envs(environment(|key| std::env::var_os(key)));
        command.args(["exit", "-stop-with-stdin"]);
        match action {
            Action::Offer => command.arg("offer"),
            Action::Connect => command.arg("-state").arg(folders()?.device).arg("connect"),
            _ => return Err(LinkError::Failed),
        };
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| LinkError::Failed)?;
        let stdin = child.stdin.as_mut().ok_or(LinkError::Failed)?;
        stdin
            .write_all(value.as_bytes())
            .await
            .map_err(|_| LinkError::Failed)?;
        stdin
            .write_all(b"\n")
            .await
            .map_err(|_| LinkError::Failed)?;
        let mut reader = BufReader::new(child.stdout.take().ok_or(LinkError::Failed)?);
        let mut ready = Zeroizing::new(String::new());
        reader
            .read_line(&mut ready)
            .await
            .map_err(|_| LinkError::Failed)?;
        let valid = match action {
            Action::Offer => ready.starts_with("anima-exit.1."),
            Action::Connect => ready.trim() == "127.0.0.1:1080",
            _ => false,
        };
        if !valid {
            return Err(LinkError::NoAnswer);
        }
        Ok(Self {
            child,
            action,
            ready,
        })
    }
}

#[tauri::command]
pub async fn link_exit<R: Runtime>(
    webview: Webview<R>,
    exit: State<'_, Exit>,
    action: Action,
    value: Option<String>,
) -> Result<Status, LinkError> {
    from_main(webview.label())?;
    let mut current = exit.0.lock().await;
    if let Some(running) = current.as_mut()
        && running
            .child
            .try_wait()
            .map_err(|_| LinkError::Failed)?
            .is_some()
    {
        *current = None;
    }
    match action {
        Action::Status => (),
        Action::Stop => {
            if let Some(mut running) = current.take() {
                running.child.kill().await.map_err(|_| LinkError::Failed)?;
            }
        }
        Action::Connect | Action::Offer => {
            if current.is_some() {
                return Err(LinkError::Busy);
            }
            let input = Zeroizing::new(value.ok_or(LinkError::Failed)?);
            *current = Some(
                timeout(Duration::from_secs(35), Running::start(action, &input))
                    .await
                    .map_err(|_| LinkError::NoAnswer)??,
            );
        }
    }
    Ok(current.as_ref().map_or_else(
        || Status {
            action: Action::Stop,
            value: String::new(),
        },
        |running| Status {
            action: running.action,
            value: running.ready.trim().to_owned(),
        },
    ))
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
