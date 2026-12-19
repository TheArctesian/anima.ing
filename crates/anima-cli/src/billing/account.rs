//! The sign-in of the Anima.ing account on this computer (HM-T68): the refresh token of `WorkOS`
//! in the key store of the command line, in an entry of its own apart from the token of each
//! hub (CMD-012). No secret is typed into the terminal (R-381), and the hub never sees it.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::Value;
use zeroize::Zeroizing;

use crate::auth::token_store::{StoreError, TokenStore};
use crate::failure::Failure;
use crate::hub::cloud::{self, CLOUD_URL, CloudError, Poll, Tokens};
use crate::hub::{Origin, Token};

/// A sign-in code lives at most ten minutes.
const CODE_LIFE: Duration = Duration::from_secs(600);

#[derive(Debug, thiserror::Error)]
pub enum AccountError {
    #[error(transparent)]
    Cloud(#[from] CloudError),
    #[error(transparent)]
    Store(#[from] StoreError),
    /// Showing the code, or the lock of the credentials, failed.
    #[error(transparent)]
    Failure(#[from] Failure),
}

pub struct Account {
    store: TokenStore,
    /// The folder of the credential lock, so that two `anima` programs never use one refresh
    /// token twice.
    lock: Option<PathBuf>,
}

/// The entry of the account: the origin of the site, which is never the origin of a hub.
fn entry() -> Result<Origin, CloudError> {
    Origin::parse(CLOUD_URL).map_err(|_| CloudError::Unavailable)
}

impl Account {
    #[must_use]
    pub const fn new(store: TokenStore, lock: Option<PathBuf>) -> Self {
        Self { store, lock }
    }

    /// The answer of the site for the account (`contracts/account-usage.md`).
    ///
    /// # Errors
    /// [`CloudError::SignedOut`] with no sign-in here or one that `WorkOS` no longer takes; a
    /// store failure; or the refusal of the site.
    pub async fn figures(&self) -> Result<Value, AccountError> {
        Ok(cloud::usage(&self.access().await?).await?)
    }

    pub(crate) async fn resources(&self, read: &crate::cloud::Read) -> Result<Value, AccountError> {
        Ok(cloud::resources(&self.access().await?, read).await?)
    }

    async fn access(&self) -> Result<Zeroizing<String>, AccountError> {
        let entry = entry()?;
        let tokens = {
            let _lock = self.locked().await?;
            let refresh = self.store.read(&entry)?.ok_or(CloudError::SignedOut)?;
            let tokens = cloud::refresh(refresh.expose()).await?;
            self.keep(&entry, &tokens)?;
            tokens
        };
        Ok(tokens.access)
    }

    /// Signs in with a one-time code that `show` shows with the address of its page.
    ///
    /// # Errors
    /// A denied or expired sign-in, a failure of `WorkOS`, or of the store.
    pub async fn sign_in(
        &self,
        show: impl FnOnce(&str, &str) -> Result<(), Failure>,
    ) -> Result<(), AccountError> {
        let entry = entry()?;
        let started = cloud::start().await?;
        if !started.page.starts_with("https://") {
            return Err(CloudError::Unavailable.into());
        }
        show(&started.user_code, &started.page)?;
        let deadline = Instant::now() + CODE_LIFE;
        let mut interval = Duration::from_secs(started.interval.clamp(1, 60));
        loop {
            if Instant::now() + interval >= deadline {
                return Err(CloudError::Expired.into());
            }
            tokio::time::sleep(interval).await;
            match cloud::poll(&started.secret).await? {
                Poll::Waiting => {}
                Poll::SlowDown => interval += Duration::from_secs(5),
                Poll::SignedIn(tokens) => {
                    let _lock = self.locked().await?;
                    return self.keep(&entry, &tokens);
                }
            }
        }
    }

    /// Whether this computer holds a sign-in of the account. It reaches no network, so a stored
    /// sign-in that `WorkOS` no longer takes still counts.
    ///
    /// # Errors
    /// A store failure.
    pub fn signed_in(&self) -> Result<bool, AccountError> {
        Ok(self.store.read(&entry()?)?.is_some())
    }

    /// Forgets the sign-in here; whether there was one.
    ///
    /// # Errors
    /// A store failure.
    pub fn forget(&self) -> Result<bool, AccountError> {
        Ok(self.store.delete(&entry()?)?)
    }

    /// `WorkOS` may give a new refresh token at each exchange; the old one then stops working.
    fn keep(&self, entry: &Origin, tokens: &Tokens) -> Result<(), AccountError> {
        let token = Token::new(Zeroizing::new(tokens.refresh.to_string()))
            .ok_or(CloudError::Unavailable)?;
        Ok(self.store.write(entry, &token)?)
    }

    async fn locked(&self) -> Result<Option<std::fs::File>, Failure> {
        match &self.lock {
            Some(folder) => crate::auth::lock::acquire(folder).await.map(Some),
            None => Ok(None),
        }
    }
}
