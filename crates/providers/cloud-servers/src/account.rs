//! One connected account and what can be asked of it.

use async_trait::async_trait;
use zeroize::Zeroizing;

use crate::{
    Caller, Credentials, FieldFault, FirstBoot, Followed, Offer, Order, Provider, ProviderError,
    Server, ServerState, Started, aws, azure, digitalocean, google, hetzner, ovhcloud, proxmox,
    vultr,
};

/// What a check of the credentials learned.
#[derive(Clone, Default)]
pub struct Connected {
    /// A name to propose for the account.
    pub label: String,
    /// The credentials to store: those of the form, with a value that the provider settled.
    pub credentials: Credentials,
}

/// The servers of one account. Each method talks to the provider.
#[async_trait]
pub trait ServerAccount: Send + Sync {
    /// Checks the credentials with a read.
    async fn connect(&self) -> Result<Connected, ProviderError>;

    async fn offer(&self) -> Result<Offer, ProviderError>;

    async fn servers(&self) -> Result<Vec<Server>, ProviderError>;

    /// `None` when the provider does not have it any more.
    async fn server(&self, id: &str) -> Result<Option<Server>, ProviderError>;

    /// Orders the server. With [`ProviderError::Unavailable`] it can exist all the same: look for
    /// its name in [`Self::servers`] and do not order again.
    async fn create(&self, order: &Order, boot: &FirstBoot) -> Result<Started, ProviderError>;

    /// The default follows the state of the server itself.
    async fn follow(&self, id: &str, follow: &str) -> Result<Followed, ProviderError> {
        followed(self.server(id).await?.as_ref(), follow)
    }

    /// Runs `script` as root in the server, after [`Followed::WantsInstall`].
    async fn install(&self, _id: &str, _script: &Zeroizing<String>) -> Result<(), ProviderError> {
        Err(ProviderError::Unexpected)
    }

    /// Deletes the server and its disk. A server that is gone already is no error.
    async fn delete(&self, id: &str) -> Result<(), ProviderError>;
}

/// What the state of the server itself says.
pub fn followed(server: Option<&Server>, follow: &str) -> Result<Followed, ProviderError> {
    match server.ok_or(ProviderError::NotFound)?.state {
        ServerState::Running => Ok(Followed::Running),
        _ => Ok(Followed::Wait(follow.to_owned())),
    }
}

/// The account of `provider` with `credentials`, which this checks for their form only.
///
/// # Errors
/// [`FieldFault`] of the first field that is not of the form.
pub fn open<'a>(
    provider: Provider,
    credentials: Credentials,
    caller: &'a dyn Caller,
) -> Result<Box<dyn ServerAccount + 'a>, FieldFault> {
    credentials.check(provider.fields())?;
    Ok(match provider {
        Provider::Hetzner => Box::new(hetzner::Hetzner::new(credentials, caller)),
        Provider::DigitalOcean => Box::new(digitalocean::DigitalOcean::new(credentials, caller)),
        Provider::Vultr => Box::new(vultr::Vultr::new(credentials, caller)),
        Provider::Aws => Box::new(aws::Aws::new(credentials, caller)),
        Provider::Azure => Box::new(azure::Azure::new(credentials, caller)),
        Provider::Google => Box::new(google::Google::open(credentials, caller)?),
        Provider::Ovhcloud => Box::new(ovhcloud::Ovhcloud::new(credentials, caller)),
        Provider::Proxmox => Box::new(proxmox::Proxmox::open(credentials, caller)?),
    })
}
