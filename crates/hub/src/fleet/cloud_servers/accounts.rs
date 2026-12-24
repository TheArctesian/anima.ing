//! The accounts of the person: connected with checked credentials, opened for one piece of work,
//! and disconnected. The credentials leave the vault only here (LOG-007).

use std::collections::BTreeMap;

use serde_json::json;
use sha2::{Digest as _, Sha256};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    CloudServers, Error,
    limits::Limits,
    model::{Account, AccountState},
    providers::{Credentials, Offer, Provider, ProviderError, ServerAccount, open},
    store,
};
use crate::{
    fleet::{
        credentials::{Secret, clear_source_secret, load_source_secret, store_source_secret},
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
        link::graphql::Record,
    },
    ids::{CloudAccountId, SourceAccountId},
};

pub(super) const NO_ACCOUNT: &str = "That cloud account is not connected to this hub.";
const TWICE: &str = "This account is connected already.";
const LABEL_RULE: &str = "Use 1 to 100 visible characters.";

/// What a person gave to connect an account.
pub(super) struct Connecting {
    pub provider: Provider,
    /// Empty for the name that the provider gives.
    pub label: String,
    pub credentials: Credentials,
    /// The account that gets these credentials in place of its own.
    pub replaces: Option<CloudAccountId>,
}

fn vault_id(id: CloudAccountId) -> SourceAccountId {
    SourceAccountId::from(Uuid::from(id))
}

/// The credentials as they are sealed: JSON with the keys in order.
fn sealed_form(credentials: &Credentials) -> Result<Zeroizing<Vec<u8>>, Error> {
    let values: BTreeMap<&str, &str> = credentials.iter().collect();
    Ok(Zeroizing::new(serde_json::to_vec(&values)?))
}

fn label_of(asked: &str, proposed: &str) -> Result<String, Error> {
    let asked = asked.trim();
    let label = if asked.is_empty() {
        crate::text::clean(proposed, 100)
    } else {
        asked.to_owned()
    };
    let length = label.chars().count();
    if (1..=100).contains(&length) && !label.chars().any(char::is_control) {
        Ok(label)
    } else {
        Err(Error::Input {
            field: "label",
            message: LABEL_RULE,
        })
    }
}

/// The words of an entry name the provider and the label, never a credential.
pub(super) fn entry(action: AuditAction, account: &Account, verb: &str) -> TrailEntry {
    TrailEntry {
        source: Source::Access,
        severity: Severity::Info,
        device: None,
        message: format!(
            "{verb} the {} account {}.",
            account.provider.name(),
            account.label
        ),
        action,
        target: AuditTarget::CloudAccount(account.id),
        change: json!({ "provider": account.provider.key(), "label": account.label }),
    }
}

impl CloudServers {
    /// Checks the credentials at the provider, then stores them sealed.
    pub(super) async fn connect(&self, asked: Connecting, by: Record) -> Result<Account, Error> {
        let known = match asked.replaces {
            Some(id) => Some(self.account(id).await?),
            None => None,
        };
        if known
            .as_ref()
            .is_some_and(|known| known.provider != asked.provider)
        {
            return Err(Error::Conflict("The account is at a different provider."));
        }
        let connected = open(asked.provider, asked.credentials, &*self.caller)?
            .connect()
            .await?;
        let form = sealed_form(&connected.credentials)?;
        let fingerprint: [u8; 32] = Sha256::digest(&*form).into();
        let id = (known.as_ref()).map_or_else(|| Uuid::now_v7().into(), |known| known.id);
        let proposed = (known.as_ref()).map_or(connected.label.as_str(), |known| &known.label);
        let label = label_of(&asked.label, proposed)?;
        let mut tx = self.db.begin().await?;
        let secret = Secret::new(form.to_vec());
        let secret = store_source_secret(&mut tx, &self.vault, vault_id(id), secret).await?;
        let account = Account {
            id,
            provider: asked.provider,
            label,
            state: AccountState::Connected,
            secret,
            fault: None,
            connected_at: known.as_ref().map_or(by.now, |known| known.connected_at),
            currency: String::new(),
            limits: Limits {
                monthly: None,
                servers: None,
            },
        };
        store::keep_account(&mut tx, &account, &fingerprint)
            .await
            .map_err(taken)?;
        let entry = match known {
            None => entry(AuditAction::Create, &account, "Connected"),
            Some(_) => entry(AuditAction::Update, &account, "Replaced the credentials of"),
        };
        by.trail().write(&mut tx, entry).await?;
        tx.commit().await?;
        // With the limits and the currency that the account has, or the first ones of a new one.
        self.account(id).await
    }

    /// Forgets the credentials and the servers of the account. The servers stay at the provider.
    pub(super) async fn disconnect(&self, id: CloudAccountId, by: Record) -> Result<(), Error> {
        let account = self.account(id).await?;
        let mut tx = self.db.begin().await?;
        store::delete_account(&mut tx, id).await?;
        clear_source_secret(&mut tx, (account.secret, vault_id(id))).await?;
        let entry = entry(AuditAction::Delete, &account, "Disconnected");
        by.trail().write(&mut tx, entry).await?;
        Ok(tx.commit().await?)
    }

    pub(super) async fn account(&self, id: CloudAccountId) -> Result<Account, Error> {
        (store::account(&self.db, id).await?).ok_or(Error::NotFound(NO_ACCOUNT))
    }

    /// The account, ready for requests.
    pub(super) async fn opened(
        &self,
        account: &Account,
    ) -> Result<Box<dyn ServerAccount + '_>, Error> {
        let from = (account.secret, vault_id(account.id));
        let secret = load_source_secret(&self.db, &self.vault, from).await?;
        let values: BTreeMap<String, Zeroizing<String>> = serde_json::from_slice(secret.expose())?;
        Ok(open(
            account.provider,
            Credentials::new(values),
            &*self.caller,
        )?)
    }

    /// What the account can make now.
    pub(super) async fn offer(&self, account: &Account) -> Result<Offer, Error> {
        let offer = self.opened(account).await?.offer().await;
        let offer = self.noted(account, offer).await?;
        // A provider whose prices could not be read names no currency.
        if !offer.currency.is_empty() && offer.currency != account.currency {
            store::set_currency(&self.db, account.id, &offer.currency).await?;
        }
        Ok(offer)
    }

    /// Keeps on the account whether the provider still takes its credentials.
    pub(super) async fn noted<T>(
        &self,
        account: &Account,
        answer: Result<T, ProviderError>,
    ) -> Result<T, Error> {
        let fault = match &answer {
            Ok(_) => None,
            Err(ProviderError::SignIn) => Some(ProviderError::SignIn.to_string()),
            // Any other refusal says nothing about the credentials.
            Err(_) => return Ok(answer?),
        };
        if account.fault != fault {
            store::set_account_fault(&self.db, account.id, fault.as_deref()).await?;
        }
        Ok(answer?)
    }
}

fn taken(error: sqlx::Error) -> Error {
    let twice =
        (error.as_database_error()).is_some_and(sqlx::error::DatabaseError::is_unique_violation);
    if twice {
        Error::Conflict(TWICE)
    } else {
        Error::Database(error)
    }
}
