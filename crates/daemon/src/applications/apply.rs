//! Deliver complete application inputs over the authenticated owner connection.
use anima_applications_wire::{
    Command, Decision, MAX_COMPOSE_BYTES, MAX_ENVIRONMENT_BYTES, MAX_REPLY_BYTES, Reply,
};
use chrono::Utc;
use daemon_core::wire::Reported;
use serde_json::Value;
use tokio::{net::UnixStream, time};

use crate::hub::work::ReleasedSecret;

use super::{CONNECT, Client, Error, PREPARATION, frame, pairing, read, send};

pub(crate) struct ApplyFiles {
    pub compose: ReleasedSecret,
    pub environment: Option<ReleasedSecret>,
}

impl ApplyFiles {
    pub(crate) fn live(&self) -> bool {
        self.compose.live() && self.environment.as_ref().is_none_or(ReleasedSecret::live)
    }
}

/// Why the owner did not hold an adopted item: a refusal changed nothing.
pub(crate) enum NotStaged {
    Refused(&'static str),
    Failed(&'static str),
}

pub(crate) struct StagedApply {
    stream: UnixStream,
    hub: pairing::Hub,
    configured: bool,
}

impl Client {
    pub(crate) async fn supports_apply(&self) -> bool {
        matches!(
            self.exchange(Command::ProbeApply, CONNECT).await,
            Ok((_, Reply::ApplyAvailable))
        )
    }

    pub(crate) async fn stage_apply(
        &self,
        item: &Value,
        files: ApplyFiles,
    ) -> Result<StagedApply, &'static str> {
        if !files.live() {
            return Err("secret_failed");
        }
        let (mut stream, reply, configured) = self
            .offer_configuration(item, true)
            .await
            .map_err(|_| "applications_off")?;
        if reply != Reply::NeedsFiles {
            return Err(reason(reply));
        }
        if !files.live() {
            return Err("secret_failed");
        }
        let reply = time::timeout(PREPARATION, async {
            frame(&mut stream, files.compose.bytes(), MAX_COMPOSE_BYTES).await?;
            if let Some(environment) = &files.environment {
                frame(&mut stream, environment.bytes(), MAX_ENVIRONMENT_BYTES).await?;
            }
            drop(files);
            read(&mut stream).await
        })
        .await
        .map_err(|_| "step_failed")?
        .map_err(|_| "step_failed")?;
        match reply {
            Reply::Ready => Ok(StagedApply {
                stream,
                hub: self.hub.clone(),
                configured,
            }),
            other => Err(reason(other)),
        }
    }
}

impl Client {
    /// Offer an `application_back`: the program reads its kept files, so the daemon sends none.
    pub(crate) async fn stage_back(&self, item: &Value) -> Result<StagedApply, &'static str> {
        let (stream, reply, configured) = self
            .offer_configuration(item, true)
            .await
            .map_err(|_| "applications_off")?;
        match reply {
            Reply::Ready => Ok(StagedApply {
                stream,
                hub: self.hub.clone(),
                configured,
            }),
            other => Err(reason(other)),
        }
    }
}

impl Client {
    /// Ask the owner to check an `adopted_apply` and hold it until the start (K10 Section 6.4.7).
    pub(crate) async fn stage_adopted(&self, item: &Value) -> Result<StagedApply, NotStaged> {
        super::identity(item).map_err(|_| NotStaged::Refused("member_unknown"))?;
        let (stream, reply) = self
            .offer(item)
            .await
            .map_err(|_| NotStaged::Refused("applications_off"))?;
        match reply {
            Reply::Ready => Ok(StagedApply {
                stream,
                hub: self.hub.clone(),
                configured: false,
            }),
            Reply::Refused { cause } => Err(NotStaged::Refused(super::container_refusal(&cause))),
            other => Err(NotStaged::Failed(reason(other))),
        }
    }
}

impl StagedApply {
    pub(crate) const fn configured(&self) -> bool {
        self.configured
    }

    pub(crate) async fn start(mut self, ack: Reported) -> Result<UnixStream, Error> {
        if ack.stop.is_some() || !self.hub.current().await || ack.lease.until <= Utc::now() {
            return Err(Error::NotAuthorized);
        }
        time::timeout(
            CONNECT,
            send(&mut self.stream, &Decision::Start, MAX_REPLY_BYTES),
        )
        .await
        .map_err(|_| Error::Connection)??;
        Ok(self.stream)
    }
}

pub(crate) fn reason(reply: Reply) -> &'static str {
    let (Reply::Failed { cause } | Reply::Refused { cause }) = reply else {
        return "step_failed";
    };
    match cause.as_str() {
        "applications_off" => "applications_off",
        "busy" => "busy",
        "file_not_permitted" => "file_not_permitted",
        "limit_disk" => "limit_disk",
        "limit_seconds" => "limit_seconds",
        "name_taken" => "name_taken",
        "migration_held" => "migration_held",
        "no_digest" => "no_digest",
        "nothing_kept" => "nothing_kept",
        "not_at_machine" => "not_at_machine",
        "orphan" => "orphan",
        "program_mismatch" => "program_mismatch",
        "protected" => "protected",
        _ => "step_failed",
    }
}
