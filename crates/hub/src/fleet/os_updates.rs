//! Owner-requested signed OS updates through Anima Link or legacy pinned SSH, and the report of
//! the Anima OS updater that the daemon of each device sends (K8 `osUpdate`, R-905).

#![expect(
    clippy::unused_async_trait_impl,
    reason = "async-graphql Enum derives async trait implementations"
)]

pub mod graphql;
mod model;
mod report;
mod store;
mod window;

pub use model::{DeviceOsUpdate, OsUpdateHistoryEntry};
pub use store::{forget as forget_report, record as record_report};

use std::time::Duration;

use async_graphql::Enum;
use serde_json::Value;

use crate::fleet::{
    ssh::{self, FixedCommand, SshLink},
    targets::Reached,
};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};

const CAPABILITIES: &[u8] = b"ANIMA-UPDATE/1 status check download activate rollback\n";

enum Connection {
    Enrolled(Reached),
    Legacy(Box<SshLink>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Enum)]
pub enum OsUpdateAction {
    Check,
    Download,
    Activate,
    Rollback,
    Schedule,
    CancelWindow,
    /// `anima-os-update unattended on`: the device restarts into a staged update with no person,
    /// inside its window (R-905).
    AutomaticOn,
    /// `anima-os-update unattended off`.
    AutomaticOff,
}

impl OsUpdateAction {
    const fn command(self) -> Result<&'static str, Error> {
        Ok(match self {
            Self::Check => "remote-check",
            Self::Download => "remote-download",
            Self::Activate => "remote-activate",
            Self::Rollback => "remote-rollback",
            Self::Schedule | Self::CancelWindow | Self::AutomaticOn | Self::AutomaticOff => {
                return Err(Error::Invalid);
            }
        })
    }

    const fn restarts(self) -> bool {
        matches!(self, Self::Activate | Self::Rollback | Self::Schedule)
    }

    /// The actions that only the private update socket takes, each as a fixed frame of
    /// [`window`]: never over SSH.
    const fn framed(self) -> bool {
        matches!(
            self,
            Self::Schedule | Self::CancelWindow | Self::AutomaticOn | Self::AutomaticOff
        )
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Link(#[from] crate::fleet::ssh::LinkError),
    #[error(
        "This device cannot provide remote OS updates. Install a signed image with compatible Anima Link update controls."
    )]
    Unsupported,
    #[error("The node did not confirm the update request. Check update status before retrying.")]
    Interrupted,
    #[error(
        "The node declined the update. Check its maintenance state and review the update again."
    )]
    Declined,
    #[error("The device returned an invalid update response.")]
    Invalid,
    #[error("The update changed. Review it again before restarting.")]
    ReviewChanged,
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("a kept OS update report cannot be read")]
    Stored(#[from] serde_json::Error),
}

async fn run(
    link: &mut Connection,
    action: Option<OsUpdateAction>,
    review: Option<&str>,
) -> Result<Value, Error> {
    if action.is_some_and(OsUpdateAction::framed) {
        return Err(Error::Invalid);
    }
    let link = match link {
        Connection::Legacy(link) => link,
        Connection::Enrolled(stream) => {
            return tokio::time::timeout(Duration::from_secs(20), exchange(stream, action, review))
                .await
                .map_err(|_| Error::Interrupted)?;
        }
    };
    let mut command = FixedCommand::new("sudo")
        .arg("-n")
        .arg("/run/current-system/sw/bin/anima-os-update")
        .arg(action.map_or(Ok("remote-status"), OsUpdateAction::command)?);
    if let Some(review) = review {
        command = command
            .arg("--review")
            .hex(&ssh::HexDigits::parse(review).ok_or(Error::Invalid)?);
    }
    let output = link.run(&command, Duration::from_secs(20)).await?;
    if output.cut || output.stdout.len() > 65536 {
        return Err(Error::Invalid);
    }
    if output.exit_status != Some(0) {
        if serde_json::from_slice::<Value>(&output.stdout)
            .is_ok_and(|value| value["ok"] == false && value["code"] == "REVIEW_CHANGED")
        {
            return Err(Error::ReviewChanged);
        }
        return Err(Error::Unsupported);
    }
    response(&output.stdout)
}

async fn exchange(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    action: Option<OsUpdateAction>,
    review: Option<&str>,
) -> Result<Value, Error> {
    let name = action
        .map_or(Ok("remote-status"), OsUpdateAction::command)?
        .trim_start_matches("remote-");
    let line = match review {
        None if !action.is_some_and(OsUpdateAction::restarts) => format!("{name}\n"),
        Some(revision)
            if action.is_some_and(OsUpdateAction::restarts)
                && revision.len() == 64
                && ssh::HexDigits::parse(revision).is_some() =>
        {
            format!("{name} {revision}\n")
        }
        _ => return Err(Error::Invalid),
    };
    send(stream, &line).await
}

async fn send(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    line: &str,
) -> Result<Value, Error> {
    // Require the exact protocol and action set before sending any command.
    let mut greeting = [0; CAPABILITIES.len()];
    stream
        .read_exact(&mut greeting)
        .await
        .map_err(|_| Error::Interrupted)?;
    if greeting != CAPABILITIES {
        return Err(Error::Unsupported);
    }
    stream
        .write_all(line.as_bytes())
        .await
        .map_err(|_| Error::Interrupted)?;
    let mut bytes = Vec::new();
    stream
        .take(65537)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| Error::Interrupted)?;
    if bytes.is_empty() {
        return Err(Error::Interrupted);
    }
    if bytes.len() > 65536 {
        return Err(Error::Invalid);
    }
    response(&bytes)
}

fn response(bytes: &[u8]) -> Result<Value, Error> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| Error::Invalid)?;
    if value["ok"] == false {
        return Err(if value["code"] == "REVIEW_CHANGED" {
            Error::ReviewChanged
        } else {
            Error::Declined
        });
    }
    if value["ok"] != true || !value["value"].is_object() {
        return Err(Error::Invalid);
    }
    Ok(value["value"].clone())
}

#[cfg(test)]
mod tests;
