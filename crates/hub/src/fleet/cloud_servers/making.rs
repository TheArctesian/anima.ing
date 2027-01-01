//! One new server: the hub writes it down, makes its place on the link and orders it once.

use std::slice::from_ref;

use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    CloudServers, Error,
    ending::Ending,
    first_boot, limits,
    model::{Account, CloudServer, Stage, is_name},
    providers::{FirstBoot, Order, ProviderError},
    releases,
    several::MOST,
    store,
};
use crate::fleet::{
    events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    link::graphql::{Admission, Desk, Record},
};

pub(super) const NAME_RULE: &str =
    "Use 1 to 63 small letters, digits and hyphens, with no hyphen at an end.";
pub(super) const ON_LINK: &str =
    "A computer of this hub has this name already. Use a different name.";
const AT_PROVIDER: &str =
    "The cloud account has a server with this name already. Use a different name.";
pub(super) const MADE_HERE: &str =
    "Anima has a cloud server with this name already. Use a different name.";
const TOO_MANY: &str = "The hub makes at most 10 servers in a minute. Try again in a minute.";

impl CloudServers {
    /// Orders the server and gives it as it is written down. An order with no answer is no error:
    /// the server can exist, so [`super::worker`] looks for it by its name and nothing orders it
    /// a second time.
    pub(super) async fn make(
        &self,
        account: &Account,
        (order, ending): (Order, Ending),
        by: Record,
    ) -> Result<CloudServer, Error> {
        let ending = ending.checked()?;
        checked_name(&order.name)?;
        self.check_pace(1, by.now).await?;
        let desk = self.desk(by.who.clone())?;
        self.check_free(account, &desk, from_ref(&order.name))
            .await?;
        let programs = releases::newest(&*self.caller, &self.releases).await?;
        let monthly = self.month(account, &order).await?;
        let mut server = planned(account, &order, (monthly, ending), &by);
        self.written_down(account, &server, &by).await?;
        match self
            .sent(account, &desk, (&server, &order, &programs))
            .await
        {
            Ok(provider_id) => {
                server.provider_id = provider_id;
                Ok(server)
            }
            Err(error) => Err(self.not_ordered(&server, error).await),
        }
    }

    /// Sends the order of a server that is written down, and gives its ID at the provider. `None`
    /// when the hub does not know it: the server can exist. An error means that there is none.
    pub(super) async fn sent(
        &self,
        account: &Account,
        desk: &Desk,
        (server, order, programs): (&CloudServer, &Order, &releases::Programs),
    ) -> Result<Option<String>, Error> {
        let user_data = self.boot(account, desk, (server, programs)).await?;
        let opened = self.opened(account).await?;
        let refused = match opened.create(order, &FirstBoot { user_data }).await {
            Ok(started) => {
                let made = (started.id.as_str(), started.follow.as_str());
                // With no ID in the database the worker finds the server by its name.
                let kept = store::set_made(&self.db, server.id, made).await;
                return Ok(kept.is_ok().then_some(started.id));
            }
            // The provider can have made it before its answer was lost or not readable.
            Err(ProviderError::Unavailable | ProviderError::Unexpected) => return Ok(None),
            Err(refused) => refused,
        };
        let _ = desk.cancel_invites(&order.name).await;
        self.noted(account, Err(refused)).await
    }

    /// Refuses `count` more servers when the hub made too many in the last minute.
    pub(super) async fn check_pace(&self, count: usize, now: DateTime<Utc>) -> Result<(), Error> {
        let recent = store::ordered_since(&self.db, now - TimeDelta::minutes(1)).await?;
        let recent = usize::try_from(recent).unwrap_or(usize::MAX);
        if recent.saturating_add(count) > MOST {
            return Err(Error::Unavailable(TOO_MANY));
        }
        Ok(())
    }

    /// A name that is in use would make it unclear which server is the one of Anima.
    pub(super) async fn check_free(
        &self,
        account: &Account,
        desk: &Desk,
        names: &[String],
    ) -> Result<(), Error> {
        let on_link = desk.names().await.map_err(Error::Link)?;
        if names.iter().any(|name| on_link.contains(name)) {
            return Err(Error::Conflict(ON_LINK));
        }
        let servers = self.opened(account).await?.servers().await;
        let servers = self.noted(account, servers).await?;
        if servers.iter().any(|server| names.contains(&server.name)) {
            return Err(Error::Conflict(AT_PROVIDER));
        }
        Ok(())
    }

    async fn boot(
        &self,
        account: &Account,
        desk: &Desk,
        (server, programs): (&CloudServer, &releases::Programs),
    ) -> Result<Zeroizing<String>, Error> {
        // An install that starts later gets its code then (`worker`).
        if account.provider.installs_after_start() {
            return Ok(Zeroizing::default());
        }
        let admission = self.admitted(desk, server).await?;
        Ok(first_boot::user_data(programs, &admission.install_code())?)
    }

    /// A new install code for the server. The hub knows the server by it when it joins.
    pub(super) async fn admitted(
        &self,
        desk: &Desk,
        server: &CloudServer,
    ) -> Result<Admission, Error> {
        // The first start of a rented server can take minutes, so its code lives as long as an invite.
        let admission = (desk.admit(&server.name, None).await).map_err(Error::Link)?;
        store::add_claim(&self.db, server.id, &admission.claim_sha256()).await?;
        Ok(admission)
    }

    async fn written_down(
        &self,
        account: &Account,
        server: &CloudServer,
        by: &Record,
    ) -> Result<(), Error> {
        let mut tx = self.db.begin().await?;
        limits::admit(&mut tx, account.id, (from_ref(server), by.now)).await?;
        kept(&mut tx, account, (server, by)).await?;
        Ok(tx.commit().await?)
    }

    /// The hub forgets a server that was not ordered or not imported, and gives `error` back.
    pub(super) async fn not_ordered(&self, server: &CloudServer, error: Error) -> Error {
        let forgotten = async {
            let mut conn = self.db.acquire().await?;
            store::delete_server(&mut conn, server.id).await
        };
        match forgotten.await {
            Ok(()) => error,
            Err(cause) => Error::Database(cause),
        }
    }
}

/// Writes the server down before its order, with its audit entry.
pub(super) async fn kept(
    conn: &mut PgConnection,
    account: &Account,
    (server, by): (&CloudServer, &Record),
) -> Result<(), Error> {
    store::add_server(&mut *conn, server)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(cause) if cause.is_unique_violation() => Error::Conflict(MADE_HERE),
            _ => Error::Database(error),
        })?;
    let entry = made_entry(account, server);
    Ok(by.trail().write(conn, entry).await?)
}

pub(super) fn checked_name(name: &str) -> Result<(), Error> {
    if is_name(name) {
        return Ok(());
    }
    Err(Error::Input {
        field: "name",
        message: NAME_RULE,
    })
}

/// The server as it is written down before the order.
pub(super) fn planned(
    account: &Account,
    order: &Order,
    (monthly, ending): (Option<f64>, Ending),
    by: &Record,
) -> CloudServer {
    let server_type = match order.size {
        Some(size) => format!(
            "{} cores, {} MB, {} GB",
            size.cores, size.memory_mb, size.disk_gb
        ),
        None => order.server_type.clone(),
    };
    CloudServer {
        id: Uuid::now_v7().into(),
        account_id: account.id,
        provider_id: None,
        name: order.name.clone(),
        location: order.location.clone(),
        server_type,
        image: order.image.clone(),
        state: Stage::Creating,
        follow: String::new(),
        fault: None,
        device_id: None,
        created_at: by.now,
        monthly,
        delete_at: ending.delete_at(by.now),
        idle_minutes: ending.idle_minutes,
        end_set_at: ending.set_at(by.now),
        end_fault: None,
        end_tried_at: None,
        imported_as: None,
        install_claims: Vec::new(),
        waits_since: None,
    }
}

fn made_entry(account: &Account, server: &CloudServer) -> TrailEntry {
    TrailEntry {
        source: Source::Access,
        severity: Severity::Info,
        device: None,
        message: format!(
            "Ordered the server {} in the {} account {}.",
            server.name,
            account.provider.name(),
            account.label
        ),
        action: AuditAction::Create,
        target: AuditTarget::CloudServer(server.id),
        change: json!({
            "account": account.label, "provider": account.provider.key(), "name": server.name,
            "location": server.location, "type": server.server_type, "image": server.image,
            "monthly": server.monthly, "deleteAt": server.delete_at, "idleMinutes": server.idle_minutes,
        }),
    }
}
