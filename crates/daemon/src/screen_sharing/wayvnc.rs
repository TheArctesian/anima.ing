//! Locally consented `WayVNC` host. Stdin is the app's lifetime; no secret leaves stdout.

mod authentication;
mod consent;
mod launch;
mod protocols;
mod publication;

use crate::config::home::Home;
use serde::Deserialize;
use std::{path::PathBuf, process::ExitCode, time::Duration};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};

pub use launch::exec_mode;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    program: PathBuf,
    socket: PathBuf,
    output: Option<String>,
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("The app's screen-sharing request was invalid.")]
    Request,
    #[error("The private WayVNC bundle is missing or unsafe. Reinstall Anima.")]
    Bundle,
    #[error(
        "Screen sharing needs this user's active Hyprland session and capture, input and clipboard protocols."
    )]
    Session,
    #[error("The active compositor does not expose a supported screen-capture protocol.")]
    Capture,
    #[error("The active compositor does not expose virtual keyboard and pointer input.")]
    Input,
    #[error("The active compositor does not expose clipboard control.")]
    Clipboard,
    #[error("Port 5900 is already in use. Stop the other screen-sharing server first.")]
    Port,
    #[error("The private screen-sharing process could not start or authenticate.")]
    Host,
    #[error("Enroll this computer's daemon with this hub before enabling screen sharing.")]
    Enrolment,
    #[error("The hub could not store the screen-sharing credential. Access stays closed.")]
    Publication,
    #[error("Screen sharing is already being prepared by another app.")]
    Busy,
}

impl Error {
    fn code(&self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Bundle => "bundle",
            Self::Session => "session",
            Self::Capture => "capture",
            Self::Input => "input",
            Self::Clipboard => "clipboard",
            Self::Port => "port",
            Self::Host => "host",
            Self::Enrolment => "enrolment",
            Self::Publication => "publication",
            Self::Busy => "busy",
        }
    }
}

/// Local selection prevents remote krfb requests or credential drift from replacing this host.
#[must_use]
pub fn selected(home: &Home) -> bool {
    consent::selected(home)
}

/// Serializes legacy setup and publication against local ownership changes.
pub(super) fn remote_guard(home: &Home) -> Option<std::fs::File> {
    match launch::claim(home) {
        Ok(guard) => Some(guard),
        Err(error) => {
            tracing::warn!(%error, "Remote screen-sharing setup could not take local ownership.");
            None
        }
    }
}

/// Internal app pipe. No tokens, credentials or server output are printed.
pub async fn run() -> ExitCode {
    let mut input = BufReader::new(tokio::io::stdin());
    let result = serve(&mut input).await;
    if let Err(ref error) = result {
        let message = format!("error:{}\n", error.code());
        let mut out = tokio::io::stdout();
        if out.write_all(message.as_bytes()).await.is_err() || out.flush().await.is_err() {
            return ExitCode::FAILURE;
        }
    }
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

async fn serve(input: &mut BufReader<tokio::io::Stdin>) -> Result<(), Error> {
    let mut line = Vec::new();
    tokio::time::timeout(
        Duration::from_secs(5),
        input.take(4097).read_until(b'\n', &mut line),
    )
    .await
    .map_err(|_| Error::Request)?
    .map_err(|_| Error::Request)?;
    if line.len() > 4096 || !line.ends_with(b"\n") {
        return Err(Error::Request);
    }
    let request: Request = serde_json::from_slice(&line).map_err(|_| Error::Request)?;
    let home =
        Home::locate(|name| std::env::var(name).ok(), false).map_err(|_| Error::Enrolment)?;
    home.ensure().map_err(|_| Error::Enrolment)?;
    let _lock = launch::claim(&home)?;
    let identity = publication::identity(&home, &request.socket)?;
    protocols::check().await?;
    if tokio::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, 5900))
        .await
        .is_ok()
    {
        return Err(Error::Port);
    }
    let password = super::password::from_os().ok_or(Error::Host)?;
    let runtime = launch::runtime()?;
    let mut selection = consent::Selection::start(&home)?;
    let mut child = launch::start(&request, &runtime, password.expose()).await?;
    let result = active(input, &mut child, (&identity, password), &mut selection).await;
    let stopped = child.kill().await;
    if stopped.is_err() && child.try_wait().map_err(|_| Error::Host)?.is_none() {
        return Err(Error::Host);
    }
    result
}

async fn active(
    input: &mut BufReader<tokio::io::Stdin>,
    child: &mut tokio::process::Child,
    publication: (&publication::Identity, daemon_core::wire::VncPassword),
    selection: &mut consent::Selection,
) -> Result<(), Error> {
    let (identity, password) = publication;
    let mut byte = [0];
    tokio::select! {
        _ = input.read(&mut byte) => return Ok(()),
        result = authentication::ready(child, password.expose()) => result?,
    }
    tokio::select! {
        _ = input.read(&mut byte) => return Ok(()),
        result = identity.publish(password) => result?,
    }
    let mut out = tokio::io::stdout();
    out.write_all(b"ready\n").await.map_err(|_| Error::Host)?;
    out.flush().await.map_err(|_| Error::Host)?;
    selection.keep();
    tokio::select! {
        _ = input.read(&mut byte) => Ok(()),
        _ = child.wait() => Err(Error::Host),
    }
}
