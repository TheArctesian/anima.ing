//! One exact change: proposed, approved by a person one time, written one time, and followed when
//! the answer of the provider was lost.

use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use uuid::Uuid;

use super::{
    DnsAccounts, Error, Who, hub_itself,
    model::{Account, Action, Change, ChangeState, Content, Record},
    proposal::{self, Wanted, arrived, at_name, conflict, note, seen, settles},
    provider::Fault,
    store,
};
use crate::{
    fleet::events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    ids::{DnsAccountId, DnsChangeId},
};

const LIFETIME: TimeDelta = TimeDelta::minutes(30);
/// Of persons, and apart from them of programs, so that no program keeps a person from a proposal.
const MOST_WAITING: i64 = 50;
const NO_CHANGE: &str = "There is no DNS change with that ID.";
const NOT_WAITING: &str = "This change does not wait for an approval any more. Prepare it again.";
const NOT_OURS: &str =
    "Anima did not make this record, so it does not change it. Change it at the provider.";
const NO_RECORD: &str = "The domain has no record with that ID.";
const MOVED: &str =
    "The records of this name changed after the proposal. Nothing was written. Prepare it again.";
const LOST: &str = "The provider did not say whether the change arrived. Read the domain again.";
const NEVER_ARRIVED: &str = "The change did not arrive at the provider. Prepare it again.";

/// What the change does, with the record that it names.
pub(super) enum Asked {
    Create(Wanted),
    Replace(String, NewValue),
    Remove(String),
}

/// The new value of a record that keeps its kind and its name.
pub(super) struct NewValue {
    pub value: String,
    pub ttl: Option<i32>,
    pub proxied: bool,
}

/// How a write ended.
enum End {
    /// The ID of the record that was written or removed.
    Done(String),
    Failed(String),
    Unknown,
}

fn line(content: &Content) -> String {
    format!("{} {} → {}", content.kind, content.name, content.value)
}

/// The change in words, for the audit log.
fn words(change: &Change) -> String {
    match (&change.before, &change.after) {
        (None, Some(after)) => format!("create {}", line(after)),
        (Some(before), None) => format!("remove {}", line(before)),
        (Some(before), Some(after)) => format!("replace {} with {}", line(before), after.value),
        (None, None) => String::new(),
    }
}

fn entry(action: AuditAction, change: &Change, (severity, said): (Severity, &str)) -> TrailEntry {
    TrailEntry {
        source: Source::Access,
        severity,
        device: None,
        message: format!("{said}: {}.", words(change)),
        action,
        target: AuditTarget::DnsChange(change.id),
        change: json!({
            "domain": change.domain_name, "record": change.record,
            "before": change.before, "after": change.after, "digest": change.digest,
        }),
    }
}

/// The record of the change, which Anima must have made.
fn ours(records: &[(Record, bool)], id: &str) -> Result<Content, Error> {
    match records.iter().find(|(record, _)| record.id == id) {
        None => Err(Error::NotFound(NO_RECORD)),
        Some((_, false)) => Err(Error::Conflict(NOT_OURS)),
        Some((record, true)) => Ok(record.content.clone()),
    }
}

impl DnsAccounts {
    /// Keeps the exact change for the approval of a person. Writes nothing at the provider.
    pub(super) async fn propose(
        &self,
        (account, domain): (DnsAccountId, &str),
        asked: Asked,
        by_person: bool,
    ) -> Result<Change, Error> {
        let account = self.account(account).await?;
        let domain = self.domain(&account, domain).await?;
        let records = self.records(&account, &domain.id).await?;
        let (action, record, before, after) = match asked {
            Asked::Create(wanted) => {
                let new = proposal::content(&wanted, &domain.name)?;
                (Action::Create, None, None, Some(new))
            }
            Asked::Replace(id, new) => {
                let before = ours(&records, &id)?;
                let after = replaced(&before, new, &domain.name)?;
                (Action::Replace, Some(id), Some(before), Some(after))
            }
            Asked::Remove(id) => {
                let before = ours(&records, &id)?;
                (Action::Remove, Some(id), Some(before), None)
            }
        };
        let records: Vec<Record> = records.into_iter().map(|(record, _)| record).collect();
        let name = after.as_ref().or(before.as_ref()).map(|one| &*one.name);
        let at = at_name(&records, name.unwrap_or_default());
        if let (Action::Create, Some(new)) = (action, &after)
            && let Some(why) = conflict(new, &domain.name, &at)
        {
            return Err(Error::Conflict(why));
        }
        let now = self.clock.now();
        let mut tx = self.db.begin().await?;
        store::one_proposal(&mut tx, by_person).await?;
        if store::waiting(&mut tx, now, by_person).await? >= MOST_WAITING {
            return Err(Error::Conflict(
                "Too many DNS changes wait for an approval.",
            ));
        }
        let mut change = Change {
            id: Uuid::now_v7().into(),
            account: account.id,
            domain: domain.id,
            domain_name: domain.name,
            action,
            record,
            before,
            after,
            seen: seen(&at),
            digest: String::new(),
            state: ChangeState::Waiting,
            fault: None,
            expires_at: now + LIFETIME,
            approved_at: None,
            by_person,
        };
        change.digest = proposal::digest(&change);
        store::propose(&mut tx, &change, now).await?;
        tx.commit().await?;
        Ok(change)
    }

    /// The changes that wait for the approval of a person. Asks no provider.
    pub(super) async fn to_approve(&self) -> Result<Vec<Change>, Error> {
        Ok(store::to_approve(&self.db, self.clock.now()).await?)
    }

    /// The change with its state now. A change whose result is open is looked up at the provider.
    pub(super) async fn change(&self, id: DnsChangeId) -> Result<Change, Error> {
        let now = self.clock.now();
        let mut change = self.stored(id).await?;
        if settles(&change, now) {
            let account = self.account(change.account).await?;
            match self.records(&account, &change.domain).await {
                Ok(_) => change = self.stored(id).await?,
                // The result stays open until the provider answers.
                Err(Error::Provider(fault)) => {
                    tracing::debug!(change = %change.id, %fault, "the result of a DNS change stays open");
                }
                Err(error) => return Err(error),
            }
        }
        if change.state == ChangeState::Waiting && change.expires_at <= now {
            change.state = ChangeState::Expired;
        }
        Ok(change)
    }

    async fn stored(&self, id: DnsChangeId) -> Result<Change, Error> {
        (store::change(&self.db, id).await?).ok_or(Error::NotFound(NO_CHANGE))
    }

    /// Refuses a change that no approval can write, before the person spends a code on it.
    pub(super) async fn waits(&self, id: DnsChangeId, digest: &str) -> Result<(), Error> {
        let change = self.stored(id).await?;
        let waits = change.state == ChangeState::Waiting && change.expires_at > self.clock.now();
        if waits && change.digest == digest {
            Ok(())
        } else {
            Err(Error::Conflict(NOT_WAITING))
        }
    }

    /// Writes the change that the person saw, one time. The work goes on when the person closes
    /// the request, so that its result is always kept.
    pub(super) async fn approve(
        &self,
        (id, digest): (DnsChangeId, String),
        who: Who,
    ) -> Result<Change, Error> {
        let hub = self.clone();
        tokio::spawn(async move { hub.write(id, &digest, &who).await }).await??;
        self.change(id).await
    }

    async fn write(&self, id: DnsChangeId, digest: &str, who: &Who) -> Result<(), Error> {
        let _turn = self.turn.lock().await;
        let change = self.claimed((id, digest), who).await?;
        let account = self.account(change.account).await?;
        let end = self.send(&account, &change).await.unwrap_or_else(|error| {
            tracing::warn!(change = %change.id, %error, "a DNS change could not be written");
            End::Failed("Nothing was written. The hub cannot open the token.".to_owned())
        });
        self.keep(&account, &change, (end, who)).await
    }

    /// Takes the change for its one write and says so in the audit log.
    async fn claimed(&self, (id, digest): (DnsChangeId, &str), who: &Who) -> Result<Change, Error> {
        let trail = self.trail(who);
        let mut tx = self.db.begin().await?;
        let Some(change) = store::claim(&mut tx, (id, digest), trail.now).await? else {
            self.stored(id).await?;
            return Err(Error::Conflict(NOT_WAITING));
        };
        let said = (Severity::Info, "Approved a DNS change");
        let approved = entry(AuditAction::Accept, &change, said);
        trail.write(&mut tx, approved).await?;
        tx.commit().await?;
        Ok(change)
    }

    /// Looks at the name again and sends the write.
    async fn send(&self, account: &Account, change: &Change) -> Result<End, Error> {
        let provider = self.opened(account).await?;
        let name = (change.after.as_ref().or(change.before.as_ref())).map(|one| &*one.name);
        let records = match provider.records(&change.domain).await {
            Ok(records) => records,
            Err(fault) => return Ok(End::Failed(format!("Nothing was written. {fault}"))),
        };
        if seen(&at_name(&records, name.unwrap_or_default())) != change.seen {
            return Ok(End::Failed(MOVED.to_owned()));
        }
        let note = note(change.id);
        let domain = &*change.domain;
        let written = match (&change.record, &change.after) {
            (None, Some(after)) => provider.create(domain, (after, &note)).await,
            (Some(record), Some(after)) => provider.replace((domain, record), (after, &note)).await,
            (Some(record), None) => {
                (provider.remove(domain, record).await).map(|()| record.clone())
            }
            (None, None) => return Ok(End::Failed(NEVER_ARRIVED.to_owned())),
        };
        Ok(match written {
            Ok(record) => End::Done(record),
            // The write can have arrived, so the records say it, and it is never sent again.
            Err(Fault::Unavailable) => match provider.records(domain).await {
                Ok(records) => arrived(change, &records).map_or(End::Unknown, End::Done),
                Err(_) => End::Unknown,
            },
            Err(fault) => End::Failed(fault.to_string()),
        })
    }

    async fn keep(
        &self,
        account: &Account,
        change: &Change,
        (end, who): (End, &Who),
    ) -> Result<(), Error> {
        let trail = self.trail(who);
        let mut tx = self.db.begin().await?;
        let (state, fault) = match &end {
            End::Done(record) => {
                let key = (account.provider, &*change.domain, &**record);
                if change.action == Action::Remove {
                    store::forget_made(&mut tx, key).await?;
                } else {
                    store::keep_made(&mut tx, key, trail.now).await?;
                }
                (ChangeState::Done, None)
            }
            End::Failed(why) => (ChangeState::Failed, Some(&**why)),
            End::Unknown => (ChangeState::Unknown, Some(LOST)),
        };
        if store::finish(&mut tx, change.id, (state, fault)).await? {
            let said = match end {
                End::Done(_) => (Severity::Info, "Wrote a DNS change"),
                End::Failed(_) => (Severity::Warning, "Did not write a DNS change"),
                End::Unknown => (
                    Severity::Warning,
                    "Does not know the result of a DNS change",
                ),
            };
            let entry = entry(AuditAction::Update, change, said);
            trail.write(&mut tx, entry).await?;
        }
        Ok(tx.commit().await?)
    }

    /// Keeps the result of each open change of the domain that its `records` show. The hub asked
    /// for them at `asked_at`.
    pub(super) async fn settle(
        &self,
        account: &Account,
        (domain, asked_at): (&str, DateTime<Utc>),
        records: &[Record],
    ) -> Result<(), Error> {
        for change in store::open(&self.db, (account.id, domain)).await? {
            if settles(&change, asked_at) {
                let end = arrived(&change, records)
                    .map_or_else(|| End::Failed(NEVER_ARRIVED.to_owned()), End::Done);
                self.keep(account, &change, (end, &hub_itself())).await?;
            }
        }
        Ok(())
    }
}

fn replaced(before: &Content, new: NewValue, domain: &str) -> Result<Content, Error> {
    let kind = super::model::RecordKind::from_key(&before.kind).ok_or(Error::Conflict(NOT_OURS))?;
    let wanted = Wanted {
        kind,
        name: before.name.clone(),
        value: new.value,
        ttl: new.ttl,
        proxied: new.proxied,
    };
    let after = proposal::content(&wanted, domain)?;
    if after == *before {
        return Err(Error::Conflict("The record says this already."));
    }
    Ok(after)
}
