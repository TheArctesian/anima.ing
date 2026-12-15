//! One local exit process. Dropping stdin stops it even when the app exits.
mod release;
mod routing;
use std::{process::Stdio, time::Duration};

use serde::{Deserialize, Serialize};
use tauri::{Manager, Runtime, Webview};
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
    Connect,
    Status,
    Stop,
}

#[derive(Default)]
pub struct Exit(Mutex<Option<Running>>);

struct Running {
    shutdown: tokio::sync::oneshot::Sender<()>,
    worker: tokio::task::JoinHandle<()>,
    node: String,
}

#[derive(Serialize)]
pub struct Status {
    action: Action,
    value: String,
}

impl Running {
    async fn start(value: &str) -> Result<Child, LinkError> {
        if value.is_empty() || value.len() > 16000 || value.contains(['\r', '\n']) {
            return Err(LinkError::Failed);
        }
        let mut command =
            Command::new(crate::carried::program(PROGRAM).ok_or(LinkError::NotCarried)?);
        command
            .env_clear()
            .envs(environment(|key| std::env::var_os(key)));
        command.args(["exit", "-stop-with-stdin"]);
        command.arg("-state").arg(folders()?.device).arg("connect");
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
        if ready.trim() != "127.0.0.1:1080" {
            return Err(LinkError::NoAnswer);
        }
        Ok(child)
    }

    fn supervise(mut child: Child, mut route: Child, node: String) -> Self {
        let (shutdown, stop) = tokio::sync::oneshot::channel();
        // Reap both processes even when the Extensions page is closed.
        let worker = tokio::spawn(async move {
            tokio::select! {
                _ = child.wait() => {},
                _ = route.wait() => {},
                _ = stop => {},
            }
            let _ = child.kill().await;
            let _ = route.wait().await;
        });
        Self {
            shutdown,
            worker,
            node,
        }
    }

    async fn stop(self) -> Result<(), LinkError> {
        let _ = self.shutdown.send(());
        timeout(Duration::from_secs(10), self.worker)
            .await
            .map_err(|_| LinkError::Busy)?
            .map_err(|_| LinkError::Failed)
    }
}

#[tauri::command]
pub async fn link_exit<R: Runtime>(
    webview: Webview<R>,
    action: Action,
    value: Option<String>,
    node: Option<String>,
) -> Result<Status, LinkError> {
    from_main(webview.label())?;
    let exit = webview.state::<Exit>();
    let mut current = exit.0.lock().await;
    let ended = current
        .as_ref()
        .is_some_and(|running| running.worker.is_finished());
    if (ended || matches!(action, Action::Stop))
        && let Some(running) = current.take()
    {
        running.stop().await?;
    }
    if matches!(action, Action::Connect) {
        if current.is_some() {
            return Err(LinkError::Busy);
        }
        let input = Zeroizing::new(value.ok_or(LinkError::Failed)?);
        let node = node.ok_or(LinkError::Failed)?;
        let mut child = timeout(Duration::from_secs(35), Running::start(&input))
            .await
            .map_err(|_| LinkError::NoAnswer)??;
        let route = timeout(Duration::from_secs(120), routing::start(&mut child))
            .await
            .map_err(|_| LinkError::NoAnswer)??;
        *current = Some(Running::supervise(child, route, node));
    }
    Ok(current.as_ref().map_or_else(
        || Status {
            action: Action::Stop,
            value: String::new(),
        },
        |running| Status {
            action: Action::Connect,
            value: running.node.clone(),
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
