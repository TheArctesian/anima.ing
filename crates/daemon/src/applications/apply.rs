//! Deliver complete application inputs over the authenticated owner connection.
use anima_applications_wire::{
    Command, Decision, MAX_COMPOSE_BYTES, MAX_ENVIRONMENT_BYTES, MAX_REPLY_BYTES, Reply,
};
use chrono::Utc;
use daemon_core::wire::{Reported, StopReason};
use serde_json::Value;
use tokio::{io::AsyncWrite, net::UnixStream, time};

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
    /// The program can cancel the apply (K10 Section 6.4.6, version 0.13).
    cancellable: bool,
    /// The hub offered the item with the mark `applicationApplyCancelV1`.
    marked: bool,
}

impl Client {
    pub(crate) async fn supports_apply(&self) -> bool {
        matches!(
            self.exchange(Command::ProbeApply, CONNECT).await,
            Ok((_, Reply::ApplyAvailable))
        )
    }

    /// Whether the program can cancel an apply (K10 Section 6.4.6, version 0.13); the claim
    /// says so to the hub.
    pub(crate) async fn supports_cancel(&self) -> bool {
        matches!(
            self.exchange(Command::ProbeCancelV1, CONNECT).await,
            Ok((_, Reply::CancelV1Available))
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
        // K10 Section 6.4.6: only an item that the hub marked starts as cancellable, so an older
        // hub never gets the step `start`.
        let is_marked = marked(item);
        let cancellable = is_marked && self.supports_cancel().await;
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
                cancellable,
                marked: is_marked,
            }),
            other => Err(reason(other)),
        }
    }
}

/// The hub offered the item to a claimant that can cancel it (`applicationApplyCancelV1`).
fn marked(item: &Value) -> bool {
    item.get(CANCEL_MARK) == Some(&Value::Bool(true))
}

/// The mark of an `application_apply` that its holder may start as cancellable.
pub(crate) const CANCEL_MARK: &str = "applicationApplyCancelV1";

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
                cancellable: false,
                marked: false,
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
                cancellable: false,
                marked: false,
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

    pub(crate) const fn cancellable(&self) -> bool {
        self.cancellable
    }

    /// The hub offered the item as cancellable, but the program starts it plain: its second
    /// probe failed, so the hub may still take a cancel that the daemon cannot send.
    pub(crate) const fn plain_though_marked(&self) -> bool {
        self.marked && !self.cancellable
    }

    /// Send the start. A stop `cancel` that the daemon drops does not hold it (K10 Section 6.4.6).
    pub(crate) async fn start(mut self, ack: Reported) -> Result<UnixStream, Error> {
        let stopped = ack
            .stop
            .is_some_and(|order| order.reason != StopReason::Cancel);
        if stopped || !self.hub.current().await || ack.lease.until <= Utc::now() {
            return Err(Error::NotAuthorized);
        }
        let decision = if self.cancellable {
            Decision::StartCancellableV1
        } else {
            Decision::Start
        };
        time::timeout(CONNECT, send(&mut self.stream, &decision, MAX_REPLY_BYTES))
            .await
            .map_err(|_| Error::Connection)??;
        Ok(self.stream)
    }
}

/// Ask the program to cancel the apply that it runs (K10 Section 6.4.6, version 0.13).
///
/// # Errors
/// The socket is closed or does not take the frame in time.
pub(crate) async fn cancel(stream: &mut (impl AsyncWrite + Unpin)) -> Result<(), Error> {
    time::timeout(CONNECT, send(stream, &Decision::Cancel, MAX_REPLY_BYTES))
        .await
        .map_err(|_| Error::Connection)?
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::marked;

    #[test]
    fn host_070_only_an_apply_that_the_hub_marked_starts_as_cancellable() {
        assert!(
            !marked(&json!({"type": "application_apply"})),
            "an older hub"
        );
        assert!(!marked(&json!({"applicationApplyCancelV1": "true"})));
        assert!(marked(&json!({"applicationApplyCancelV1": true})));
    }
}
