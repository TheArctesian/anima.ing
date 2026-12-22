//! One new server: the hub writes it down, makes its place on the link and orders it once.

use chrono::TimeDelta;
use serde_json::json;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    CloudServers, Error, first_boot,
    model::{Account, CloudServer, Stage, is_name},
    providers::{FirstBoot, Order, ProviderError},
    releases, store,
};
use crate::fleet::{
    events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    link::graphql::{Desk, Record},
};

const NAME_RULE: &str = "Use 1 to 63 small letters, digits and hyphens, with no hyphen at an end.";
const ON_LINK: &str = "A computer of this hub has this name already. Use a different name.";
const AT_PROVIDER: &str =
    "The cloud account has a server with this name already. Use a different name.";
const MADE_HERE: &str = "Anima made a server with this name already. Use a different name.";
const TOO_MANY: &str = "The hub makes at most 10 servers in a minute. Try again in a minute.";
const MOST_A_MINUTE: i64 = 10;

impl CloudServers {
    /// Orders the server and gives it as it is written down. An order with no answer is no error:
    /// the server can exist, so [`super::worker`] looks for it by its name and nothing orders it
    /// a second time.
    pub(super) async fn make(
        &self,
        account: &Account,
        order: Order,
        by: Record,
    ) -> Result<CloudServer, Error> {
        if !is_name(&order.name) {
            return Err(Error::Input {
                field: "name",
                message: NAME_RULE,
            });
        }
        let recent = store::ordered_since(&self.db, by.now - TimeDelta::minutes(1)).await?;
        if recent >= MOST_A_MINUTE {
            return Err(Error::Unavailable(TOO_MANY));
        }
        let desk = self.desk(by.who.clone())?;
        self.check_free(account, &desk, &order.name).await?;
        let programs = releases::newest(&*self.caller, &self.releases).await?;
        let mut server = self.written_down(account, &order, &by).await?;
        // An install that starts later gets its code then (`worker`).
        let boot = if account.provider.installs_after_start() {
            Ok(Zeroizing::default())
        } else {
            self.boot(&desk, &order.name, &programs).await
        };
        let boot = match boot {
            Ok(user_data) => FirstBoot { user_data },
            Err(error) => return Err(self.not_ordered(&server, error).await),
        };
        let opened = self.opened(account).await?;
        let started = opened.create(&order, &boot).await;
        match self.noted(account, started).await {
            Ok(started) => {
                let made = (started.id.as_str(), started.follow.as_str());
                store::set_made(&self.db, server.id, made).await?;
                server.provider_id = Some(started.id);
                Ok(server)
            }
            Err(Error::Provider(ProviderError::Unavailable)) => Ok(server),
            Err(error) => {
                let _ = desk.cancel_invites(&order.name).await;
                Err(self.not_ordered(&server, error).await)
            }
        }
    }

    /// A name that is in use would make it unclear which server is the one of Anima.
    async fn check_free(&self, account: &Account, desk: &Desk, name: &str) -> Result<(), Error> {
        if !desk.addresses(name).await.map_err(Error::Link)?.is_empty() {
            return Err(Error::Conflict(ON_LINK));
        }
        let servers = self.opened(account).await?.servers().await;
        let servers = self.noted(account, servers).await?;
        if servers.iter().any(|server| server.name == name) {
            return Err(Error::Conflict(AT_PROVIDER));
        }
        Ok(())
    }

    async fn boot(
        &self,
        desk: &Desk,
        name: &str,
        programs: &releases::Programs,
    ) -> Result<Zeroizing<String>, Error> {
        let admission = desk.admit(name).await.map_err(Error::Link)?;
        Ok(first_boot::user_data(programs, &admission.install_code())?)
    }

    async fn written_down(
        &self,
        account: &Account,
        order: &Order,
        by: &Record,
    ) -> Result<CloudServer, Error> {
        let server_type = match order.size {
            Some(size) => format!(
                "{} cores, {} MB, {} GB",
                size.cores, size.memory_mb, size.disk_gb
            ),
            None => order.server_type.clone(),
        };
        let server = CloudServer {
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
        };
        let mut tx = self.db.begin().await?;
        store::add_server(&mut tx, &server).await.map_err(|error| {
            match error.as_database_error() {
                Some(cause) if cause.is_unique_violation() => Error::Conflict(MADE_HERE),
                _ => Error::Database(error),
            }
        })?;
        let entry = made_entry(account, &server);
        by.trail().write(&mut tx, entry).await?;
        tx.commit().await?;
        Ok(server)
    }

    /// The provider has no such server, so the hub forgets it and gives `error` back.
    async fn not_ordered(&self, server: &CloudServer, error: Error) -> Error {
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
        }),
    }
}
