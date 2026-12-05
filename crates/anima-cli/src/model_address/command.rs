use std::path::PathBuf;

use serde_json::{Value, json};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::failure::{Failure, exit};
use crate::hub::{Hub, Origin, Token};
use crate::invocation::Invocation;

use super::{hub, listener};

const KEYCHAIN_SERVICE: &str = "ing.anima.cli.model-address";
const CREDENTIAL: &str = include_str!("credential.graphql");

#[derive(Debug, clap::Subcommand)]
pub enum AddressCommand {
    /// Give this computer a model-address credential for one enrolled device.
    Register {
        #[arg(long)]
        device: Uuid,
    },
    /// Run the local service in the foreground.
    Run {
        #[arg(long, default_value_t = 7342, value_parser = clap::value_parser!(u16).range(1024..))]
        port: u16,
        /// The configured home of the same-user model daemon, when it uses a private home.
        #[arg(long)]
        daemon_home: Option<PathBuf>,
    },
    /// Revoke the device credential at the hub and remove the local copy.
    Revoke {
        #[arg(long)]
        device: Uuid,
    },
}

impl AddressCommand {
    /// Runs a local model-address action.
    ///
    /// # Errors
    /// Returns a fixed error if the hub, key store, or listener is unavailable.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Register { device } => register(invocation, device).await,
            Self::Run { port, daemon_home } => run(invocation, port, daemon_home).await,
            Self::Revoke { device } => revoke(invocation, device).await,
        }
    }
}

async fn register(invocation: &Invocation, device: Uuid) -> Result<(), Failure> {
    let mut receipt = hub::query(
        &invocation.hub()?,
        (
            "IssueModelAddressCredential",
            CREDENTIAL,
            "issueModelAddressCredential",
        ),
        json!({ "device": device }),
    )
    .await
    .map_err(|_| {
        unavailable("The hub did not issue a model-address credential for that device.")
    })?;
    let Value::String(secret) = receipt["value"].take() else {
        return Err(unavailable(
            "The hub did not return a model-address credential.",
        ));
    };
    let secret = Zeroizing::new(secret);
    if !secret.starts_with("anima-ma-") {
        return Err(unavailable(
            "The hub returned an unexpected credential type.",
        ));
    }
    let encoded =
        Zeroizing::new(serde_json::to_string(&(device, secret.as_str())).map_err(|_| key_store())?);
    if entry(&invocation.origin()?)?
        .set_password(encoded.as_str())
        .is_err()
    {
        let _ = revoke_remote(invocation, device).await;
        return Err(key_store());
    }
    invocation
        .output
        .note("The device credential is in the operating system key store.");
    Ok(())
}

async fn run(
    invocation: &Invocation,
    port: u16,
    daemon_home: Option<PathBuf>,
) -> Result<(), Failure> {
    let hub = registered_hub(invocation.origin()?)?;
    let directory = inventory_directory(daemon_home)
        .ok_or_else(|| unavailable("The same-user daemon runtime directory is unavailable."))?;
    let service = listener::ModelAddress::new(hub, port, directory)
        .await
        .map_err(|_| unavailable("The model key is not on this computer yet."))?;
    listener::run(service).await.map_err(|error| {
        if error.kind() == std::io::ErrorKind::AddrInUse {
            unavailable(
                "The model-address port is already in use. Do not send the model key to it.",
            )
        } else {
            unavailable("The local model address stopped.")
        }
    })
}

async fn revoke(invocation: &Invocation, device: Uuid) -> Result<(), Failure> {
    revoke_remote(invocation, device).await?;
    let entry = entry(&invocation.origin()?)?;
    if saved(&entry)?.is_none_or(|(bound, _)| bound != device) {
        return Ok(());
    }
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(key_store()),
    }
}

async fn revoke_remote(invocation: &Invocation, device: Uuid) -> Result<(), Failure> {
    let value = hub::query(
        &invocation.hub()?,
        (
            "RevokeModelAddressCredential",
            CREDENTIAL,
            "revokeModelAddressCredential",
        ),
        json!({ "device": device }),
    )
    .await
    .map_err(|_| unavailable("The hub could not revoke the model-address credential."))?;
    if value.as_bool() != Some(true) {
        return Err(unavailable("The hub did not confirm revocation."));
    }
    Ok(())
}

fn entry(origin: &Origin) -> Result<keyring::Entry, Failure> {
    keyring::Entry::new(KEYCHAIN_SERVICE, &origin.as_text()).map_err(|_| key_store())
}

fn saved(entry: &keyring::Entry) -> Result<Option<(Uuid, Zeroizing<String>)>, Failure> {
    let text = match entry.get_password() {
        Ok(text) => Zeroizing::new(text),
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(_) => return Err(key_store()),
    };
    let (device, key): (Uuid, String) =
        serde_json::from_str(text.as_str()).map_err(|_| key_store())?;
    Ok(Some((device, Zeroizing::new(key))))
}

pub(super) fn inventory_directory(home: Option<PathBuf>) -> Option<PathBuf> {
    let path = match home {
        Some(home) => home,
        None => user_runtime()?.join("anima-daemon"),
    };
    path.is_absolute().then(|| path.join("model-address"))
}

#[cfg(target_os = "linux")]
fn user_runtime() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)
}

#[cfg(target_os = "macos")]
fn user_runtime() -> Option<PathBuf> {
    let output = std::process::Command::new("/usr/bin/getconf")
        .arg("DARWIN_USER_TEMP_DIR")
        .env_clear()
        .output()
        .ok()?;
    let path = String::from_utf8(output.stdout).ok()?;
    output
        .status
        .success()
        .then(|| PathBuf::from(path.trim_end_matches(['\n', '\r'])))
}

fn key_store() -> Failure {
    unavailable("The operating system key store could not access the model-address credential.")
}

fn unavailable(message: &str) -> Failure {
    Failure::Ended {
        message: message.to_owned(),
        status: exit::UNAVAILABLE,
    }
}

pub(super) fn registered_hub(origin: Origin) -> Result<Hub, Failure> {
    let (_, token) = saved(&entry(&origin)?)?
        .ok_or_else(|| unavailable("Register the model address for this hub first."))?;
    if !token.starts_with("anima-ma-") {
        return Err(key_store());
    }
    let token = Token::new(token).ok_or_else(key_store)?;
    Ok(Hub::new(origin, Some(token))?)
}
