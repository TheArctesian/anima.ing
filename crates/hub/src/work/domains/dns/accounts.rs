//! The accounts: connected with a token that the provider took, read, and disconnected. The token
//! leaves the vault only here (LOG-007).

use std::time::Duration;

use serde_json::json;
use sha2::{Digest as _, Sha256};
use tokio::sync::MutexGuard;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    DnsAccounts, Error, Who,
    cloudflare::{self, Cloudflare},
    model::{Account, Domain, Record},
    provider::{Fault, Provider},
    store,
};
use crate::{
    fleet::{
        credentials::{Secret, clear_source_secret, load_source_secret, store_source_secret},
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    },
    ids::{DnsAccountId, SourceAccountId},
};

/// Shorter than the 30 seconds that `anima` waits for an answer.
const TURN_TIME: Duration = Duration::from_secs(15);
const NO_ACCOUNT: &str = "That DNS account is not connected to this hub.";
const NO_DOMAIN: &str = "The account has no domain with that ID.";
const TWICE: &str = "This token is connected already.";
const NO_DOMAINS: &str =
    "The token shows no domain. Give it the permissions of the link, for all domains.";

/// What a person gave to connect an account.
pub(super) struct Connecting {
    pub provider: Provider,
    /// Empty for the name that the provider gives.
    pub label: String,
    pub token: Zeroizing<String>,
    /// The account that gets this token in place of its own.
    pub replaces: Option<DnsAccountId>,
}

fn vault_id(id: DnsAccountId) -> SourceAccountId {
    SourceAccountId::from(Uuid::from(id))
}

fn label_of(asked: &str, proposed: &str) -> Result<String, Error> {
    let label = match asked.trim() {
        "" => proposed.chars().take(100).collect(),
        asked => asked.to_owned(),
    };
    if (1..=100).contains(&label.chars().count()) && !label.chars().any(char::is_control) {
        Ok(label)
    } else {
        Err(Error::Input {
            field: "label",
            message: "Use 1 to 100 visible characters.",
        })
    }
}

/// The words of an entry name the provider and the label, never the token.
fn entry(action: AuditAction, account: &Account, verb: &str) -> TrailEntry {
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
        target: AuditTarget::DnsAccount(account.id),
        change: json!({ "provider": account.provider.key(), "label": account.label }),
    }
}

impl DnsAccounts {
    /// Lists the domains with the token, then stores it sealed.
    pub(super) async fn connect(&self, asked: Connecting, who: &Who) -> Result<Account, Error> {
        let known = match asked.replaces {
            Some(id) => Some(self.account(id).await?),
            None => None,
        };
        if (known.as_ref()).is_some_and(|known| known.provider != asked.provider) {
            return Err(Error::Conflict("The account is at a different provider."));
        }
        let token = Zeroizing::new(asked.token.trim().to_owned());
        if let Some(message) = cloudflare::refusal(&token) {
            return Err(Error::Input {
                field: "token",
                message,
            });
        }
        let fingerprint: [u8; 32] = Sha256::digest(token.as_bytes()).into();
        let secret = Secret::new(token.as_bytes().to_vec());
        let domains = self.with(token).domains().await?;
        let owner = (domains.first()).ok_or(Error::Conflict(NO_DOMAINS))?;
        let proposed = match &known {
            Some(known) => &known.label,
            None if owner.owner.is_empty() => asked.provider.name(),
            None => &owner.owner,
        };
        let label = label_of(&asked.label, proposed)?;
        let id = (known.as_ref()).map_or_else(|| Uuid::now_v7().into(), |known| known.id);
        let _turn = self.after_a_write().await?;
        if known.is_some() {
            // Not back again when a person disconnected it while the provider answered.
            self.account(id).await?;
        }
        let trail = self.trail(who);
        let mut tx = self.db.begin().await?;
        let account = Account {
            id,
            provider: asked.provider,
            label,
            secret: store_source_secret(&mut tx, &self.vault, vault_id(id), secret).await?,
            fault: None,
            connected_at: (known.as_ref()).map_or(trail.now, |known| known.connected_at),
        };
        (store::keep_account(&mut tx, &account, &fingerprint).await).map_err(taken)?;
        let entry = match known {
            None => entry(AuditAction::Create, &account, "Connected"),
            Some(_) => entry(AuditAction::Update, &account, "Replaced the token of"),
        };
        trail.write(&mut tx, entry).await?;
        tx.commit().await?;
        Ok(account)
    }

    /// Forgets the token and the proposals. The records stay at the provider.
    pub(super) async fn disconnect(&self, id: DnsAccountId, who: &Who) -> Result<(), Error> {
        let _turn = self.after_a_write().await?;
        let account = self.account(id).await?;
        let mut tx = self.db.begin().await?;
        if !store::delete_account(&mut tx, id).await? {
            return Err(Error::NotFound(NO_ACCOUNT));
        }
        clear_source_secret(&mut tx, (account.secret, vault_id(id))).await?;
        let entry = entry(AuditAction::Delete, &account, "Disconnected");
        self.trail(who).write(&mut tx, entry).await?;
        Ok(tx.commit().await?)
    }

    /// The turn after a write that is on its way, so that its result is kept and said.
    async fn after_a_write(&self) -> Result<MutexGuard<'_, ()>, Error> {
        (tokio::time::timeout(TURN_TIME, self.turn.lock()).await)
            .map_err(|_| Error::Conflict("A DNS change is being written now. Try again soon."))
    }

    pub(super) async fn account(&self, id: DnsAccountId) -> Result<Account, Error> {
        (store::account(&self.db, id).await?).ok_or(Error::NotFound(NO_ACCOUNT))
    }

    fn with(&self, token: Zeroizing<String>) -> Cloudflare<'_> {
        Cloudflare {
            caller: &*self.caller,
            token,
        }
    }

    /// The account, ready for requests.
    pub(super) async fn opened(&self, account: &Account) -> Result<Cloudflare<'_>, Error> {
        let from = (account.secret, vault_id(account.id));
        let secret = load_source_secret(&self.db, &self.vault, from).await?;
        let token = std::str::from_utf8(secret.expose())?;
        Ok(self.with(Zeroizing::new(token.to_owned())))
    }

    /// The domains that the token reaches now, by name. Keeps on the account whether the
    /// provider still takes the token.
    pub(super) async fn domains(&self, account: &Account) -> Result<Vec<Domain>, Error> {
        let domains = self.opened(account).await?.domains().await;
        let fault = match &domains {
            Ok(_) => None,
            Err(Fault::Token) => Some(Fault::Token.to_string()),
            // Any other fault says nothing about the token.
            Err(_) => return Ok(domains?),
        };
        if account.fault != fault {
            store::set_fault(&self.db, account.id, fault.as_deref()).await?;
        }
        let mut domains = domains?;
        domains.sort_by(|one, other| one.name.cmp(&other.name));
        Ok(domains)
    }

    pub(super) async fn domain(&self, account: &Account, id: &str) -> Result<Domain, Error> {
        (self.domains(account).await?.into_iter())
            .find(|domain| domain.id == id)
            .ok_or(Error::NotFound(NO_DOMAIN))
    }

    /// The records of a domain now, each with whether Anima made it.
    pub(super) async fn records(
        &self,
        account: &Account,
        domain: &str,
    ) -> Result<Vec<(Record, bool)>, Error> {
        // A write can arrive while the provider lists the records.
        let asked_at = self.clock.now();
        let records = self.opened(account).await?.records(domain).await?;
        self.settle(account, (domain, asked_at), &records).await?;
        let made = store::made(&self.db, (account.provider, domain)).await?;
        let with_maker = records.into_iter().map(|record| {
            let ours = made.contains(&record.id);
            (record, ours)
        });
        Ok(with_maker.collect())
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
