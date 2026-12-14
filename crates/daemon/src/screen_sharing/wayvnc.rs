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

/// `screen-sharing-host` is the app's pipe; `screen-sharing-host --unit` is the user unit of
/// `anima-daemon screen-sharing on` (LVS-W4). No tokens, credentials or server output are printed.
pub async fn run(args: &[String]) -> ExitCode {
    match args {
        [] => pipe().await,
        [flag] if flag == "--unit" => unit().await,
        _ => ExitCode::FAILURE,
    }
}

/// Stdin carries the request, then holds the host open until the app closes it.
async fn pipe() -> ExitCode {
    let mut input = BufReader::new(tokio::io::stdin());
    let result = match request(&mut input).await {
        Ok(request) => {
            let ended = async move {
                let mut byte = [0];
                let _closed = input.read(&mut byte).await;
            };
            serve(&request, Lifetime::Pipe, ended).await
        }
        Err(error) => Err(error),
    };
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

/// systemd holds the host: ready goes to its notify socket and `SIGTERM` stops it.
async fn unit() -> ExitCode {
    let ended = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut terminate) => {
                terminate.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    let result = match super::switch::unit_paths() {
        Some((program, socket)) => {
            let request = Request {
                program,
                socket,
                output: None,
            };
            serve(&request, Lifetime::Unit, ended).await
        }
        None => Err(Error::Bundle),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn request(input: &mut BufReader<tokio::io::Stdin>) -> Result<Request, Error> {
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
    serde_json::from_slice(&line).map_err(|_| Error::Request)
}

/// Who holds the host, and so where its ready line goes.
#[derive(Clone, Copy)]
enum Lifetime {
    Pipe,
    Unit,
}

impl Lifetime {
    async fn announce(self) -> Result<(), Error> {
        match self {
            Self::Pipe => {
                let mut out = tokio::io::stdout();
                out.write_all(b"ready\n").await.map_err(|_| Error::Host)?;
                out.flush().await.map_err(|_| Error::Host)
            }
            Self::Unit => super::switch::notify_ready().map_err(|_| Error::Host),
        }
    }
}

async fn serve(
    request: &Request,
    lifetime: Lifetime,
    ended: impl Future<Output = ()>,
) -> Result<(), Error> {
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
    let mut child = launch::start(request, &runtime, password.expose()).await?;
    let held = Held {
        lifetime,
        child: &mut child,
        selection: &mut selection,
    };
    let result = active(std::pin::pin!(ended), held, (&identity, password)).await;
    let stopped = child.kill().await;
    if stopped.is_err() && child.try_wait().map_err(|_| Error::Host)?.is_none() {
        return Err(Error::Host);
    }
    result
}

/// The running host and what keeps it.
struct Held<'a> {
    lifetime: Lifetime,
    child: &'a mut tokio::process::Child,
    selection: &'a mut consent::Selection,
}

async fn active(
    mut ended: std::pin::Pin<&mut impl Future<Output = ()>>,
    held: Held<'_>,
    publication: (&publication::Identity, daemon_core::wire::VncPassword),
) -> Result<(), Error> {
    let (identity, password) = publication;
    tokio::select! {
        () = ended.as_mut() => return Ok(()),
        result = authentication::ready(held.child, password.expose()) => result?,
    }
    tokio::select! {
        () = ended.as_mut() => return Ok(()),
        result = identity.publish(password) => result?,
    }
    held.lifetime.announce().await?;
    held.selection.keep();
    tokio::select! {
        () = ended => Ok(()),
        _ = held.child.wait() => Err(Error::Host),
    }
}
