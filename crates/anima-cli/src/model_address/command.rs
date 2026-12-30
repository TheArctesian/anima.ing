use std::path::PathBuf;

use uuid::Uuid;
use zeroize::Zeroizing;

use crate::failure::{Failure, exit};
use crate::hub::{Hub, Origin, Token};
use crate::invocation::Invocation;

use super::documents::{
    IssueModelAddressCredential, RevokeModelAddressCredential, issue_model_address_credential,
    revoke_model_address_credential,
};
use super::listener;

const KEYCHAIN_SERVICE: &str = "ing.anima.cli.model-address";

#[derive(Debug, clap::Subcommand)]
pub enum AddressCommand {
    /// Give this computer a model-address credential for one enrolled device.
    Register {
        #[arg(long)]
        device: Uuid,
        /// Register only if this enrolled device has never had a credential.
        #[arg(long)]
        first_use: bool,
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
            Self::Register { device, first_use } => {
                if first_use {
                    register_first(&invocation.hub()?, device).await?;
                } else {
                    register(invocation, device).await?;
                }
                invocation
                    .output
                    .note("The device credential is in the operating system key store.");
                Ok(())
            }
            Self::Run { port, daemon_home } => run(invocation, port, daemon_home).await,
            Self::Revoke { device } => revoke(invocation, device).await,
        }
    }
}

async fn register(invocation: &Invocation, device: Uuid) -> Result<(), Failure> {
    let receipt = invocation
        .hub()?
        .run::<IssueModelAddressCredential>(issue_model_address_credential::Variables {
            device: device.to_string(),
        })
        .await
        .map_err(|_| {
            unavailable("The hub did not issue a model-address credential for that device.")
        })?;
    let secret = Zeroizing::new(receipt.issue_model_address_credential.value);
    let encoded = encode(device, &secret)?;
    if entry(&invocation.origin()?)?
        .set_password(encoded.as_str())
        .is_err()
    {
        let _ = revoke_remote(invocation, device).await;
        return Err(key_store());
    }
    Ok(())
}

fn encode(device: Uuid, secret: &str) -> Result<Zeroizing<String>, Failure> {
    if !secret.starts_with("anima-ma-") {
        return Err(unavailable(
            "The hub returned an unexpected credential type.",
        ));
    }
    serde_json::to_string(&(device, secret))
        .map(Zeroizing::new)
        .map_err(|_| key_store())
}

pub(super) async fn registered(origin: Origin) -> Result<bool, Failure> {
    tokio::task::spawn_blocking(move || Ok(saved(&entry(&origin)?)?.is_some()))
        .await
        .map_err(|_| key_store())?
}

pub(super) async fn register_first(hub: &Hub, device: Uuid) -> Result<(), Failure> {
    use super::documents::{FirstModelAddressCredential, first_model_address_credential};
    if registered(hub.origin().clone()).await? {
        return Err(unavailable(
            "A model-address credential is already present.",
        ));
    }
    let receipt = hub
        .run::<FirstModelAddressCredential>(first_model_address_credential::Variables {
            device: device.to_string(),
        })
        .await
        .map_err(|_| unavailable("The hub did not allow first-time model registration."))?;
    let issued = receipt.issue_model_address_credential;
    let secret = Zeroizing::new(issued.value);
    if issued.device != device.to_string() {
        return Err(unavailable("The hub returned a different device."));
    }
    // Never revoke on a failed first-use write. A manual rotation may have won meanwhile.
    let encoded = encode(device, &secret)?;
    let origin = hub.origin().clone();
    tokio::task::spawn_blocking(move || {
        let slot = entry(&origin)?;
        if saved(&slot)?.is_some() {
            return Err(unavailable(
                "A model-address credential is already present.",
            ));
        }
        slot.set_password(encoded.as_str()).map_err(|_| key_store())
    })
    .await
    .map_err(|_| key_store())?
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
    let receipt = invocation
        .hub()?
        .run::<RevokeModelAddressCredential>(revoke_model_address_credential::Variables {
            device: device.to_string(),
        })
        .await
        .map_err(|_| unavailable("The hub could not revoke the model-address credential."))?;
    if !receipt.revoke_model_address_credential {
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

/// Where the daemon of this user says which models run; the speech model of voice control is in it.
#[must_use]
pub fn speech_folder() -> Option<PathBuf> {
    inventory_directory(None)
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
