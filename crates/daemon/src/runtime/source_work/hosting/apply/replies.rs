//! The replies of the applications program to one apply, until it ends (K10 Section 6.4.6).
use anima_applications_wire::{Health, Reply};
use daemon_core::wire::{AdoptedVerb, WorkState};
use tokio::{
    io::AsyncWriteExt as _,
    net::UnixStream,
    time::{self, Instant},
};

use crate::applications::{self, apply_failure};

use super::{End, lease::Lease};

pub(super) async fn observe(
    mut stream: UnixStream,
    lease: &mut Lease<'_>,
    drain_by: Instant,
    options: (Option<AdoptedVerb>, bool),
) -> Result<End, End> {
    let result = result_of(&mut stream, lease, options).await;
    if let Err(end) = result {
        let _ = stream.shutdown().await;
        let drained = time::timeout_at(
            drain_by,
            tokio::io::copy(&mut stream, &mut tokio::io::sink()),
        )
        .await;
        if matches!(end, End::Stopped(_) | End::Expired) && !matches!(drained, Ok(Ok(_))) {
            return Err(End::Failed("orphan"));
        }
        return Err(end);
    }
    result
}

pub(super) async fn result_of(
    stream: &mut UnixStream,
    lease: &mut Lease<'_>,
    (adopted_action, configured): (Option<AdoptedVerb>, bool),
) -> Result<End, End> {
    let (mut reader, mut writer) = stream.split();
    let mut phase = WorkState::Running;
    loop {
        let reply = next_reply((&mut reader, &mut writer), lease, phase).await?;
        match reply {
            Reply::Starting if phase == WorkState::Running && lease.cancel.starting() => {
                lease.step("start");
                lease.confirm(phase).await?;
            }
            Reply::Cancelled if phase == WorkState::Running && lease.cancel.sent() => {
                return Ok(End::Cancelled);
            }
            Reply::CheckingHealth if phase == WorkState::Running => {
                phase = WorkState::Finishing;
                lease.step("check_health");
                lease.confirm(phase).await?;
            }
            Reply::Output { text } if phase == WorkState::Running => {
                lease.output(&text)?;
                lease.confirm(phase).await?;
            }
            Reply::Applied {
                health: Health::NotWaited,
            } if phase == WorkState::Running && adopted_action == Some(AdoptedVerb::Stop) => {
                // A Stop has no health wait, but the hub requires Finishing before Done.
                lease.confirm(WorkState::Finishing).await?;
                return Ok(End::Applied(Health::NotWaited));
            }
            Reply::Applied { health } if phase == WorkState::Finishing && !configured => {
                return Ok(End::Applied(health));
            }
            Reply::WentBack {
                health,
                data_not_restored,
            } if phase == WorkState::Finishing && !configured => {
                return Ok(End::WentBack(health, data_not_restored));
            }
            Reply::AppliedWithConfigurationV1 {
                health,
                configuration,
            } if phase == WorkState::Finishing && configured => {
                return Ok(End::Configured(health, configuration));
            }
            Reply::WentBackWithConfigurationV1 {
                health,
                data_not_restored,
                configuration,
            } if phase == WorkState::Finishing && configured => {
                return Ok(End::WentBackConfigured(
                    health,
                    data_not_restored,
                    configuration,
                ));
            }
            other @ Reply::Failed { .. } => return Err(End::Failed(apply_failure(other))),
            _ => return Err(End::Failed("orphan")),
        }
    }
}

/// The next reply of the program. A cancel that the hub asks meanwhile goes to the program at
/// once, and the read goes on (K10 Section 6.4.6).
async fn next_reply(
    (reader, writer): (
        &mut tokio::net::unix::ReadHalf<'_>,
        &mut tokio::net::unix::WriteHalf<'_>,
    ),
    lease: &mut Lease<'_>,
    phase: WorkState,
) -> Result<Reply, End> {
    let mut read = std::pin::pin!(applications::read(reader));
    loop {
        if lease.cancel.take_asked() {
            applications::cancel(writer)
                .await
                .map_err(|_| End::Failed("orphan"))?;
        }
        if let Some(reply) = lease.until_asked(phase, read.as_mut()).await? {
            return reply.map_err(|_| End::Failed("orphan"));
        }
    }
}
