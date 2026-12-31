//! The task that writes the frames of the runner to the store (K12 Sections 6 and 8.2, tasks TH217
//! and TH218). The channel hands it each `refresh` that passed its checks and each `installed`,
//! through a bounded queue ([`channel::Link::store_frames`]); a full queue gives `refused` to a
//! refresh at once. For a refresh the task checks that the bytes are one JSON object, seals them
//! for the account of the run, keeps them when the run's revision is still the current one (the
//! first refresh of a revision wins, OD-THR156), writes `agent.sign_in.refresh` in the same
//! transaction and answers `refreshAck` with the new revision. The bytes are wiped when the
//! refresh is dropped. For an install it writes `agent.install` ([`super::installs`]).
//!
//! I/O edge: the log holds the fault word of [`Error`] only, never a byte of a sign-in (LOG-007).

use std::sync::Arc;

use anima_runner_channel::{
    message::{RefreshOutcome, from_runner::Refresh},
    secret,
};
use sqlx::PgPool;
use tokio::sync::mpsc;

use super::{
    super::{
        Error,
        model::Program,
        sign_ins::{self, Refreshed},
        trail::HUB_CLIENT,
    },
    SignIn, channel, from_channel,
};
use crate::{
    clock::Clock,
    fleet::{
        credentials::Vault,
        events::{Bus, Operator, Trail},
    },
    ids::AgentAccountId,
};

/// What the task needs of the hub.
pub struct Keeping {
    pub db: PgPool,
    pub vault: Vault,
    pub bus: Bus,
    pub clock: Arc<dyn Clock>,
}

/// Writes each frame of `frames` and answers each refresh on `link`, until the queue closes.
pub async fn serve(
    link: channel::Link,
    mut frames: mpsc::Receiver<channel::StoreFrame>,
    keeping: Keeping,
) {
    while let Some(frame) = frames.recv().await {
        let (account, refresh) = match frame {
            channel::StoreFrame::Refresh(account, refresh) => (account, refresh),
            channel::StoreFrame::Installed(installed) => {
                keeping.installed(&installed).await;
                continue;
            }
        };
        let run = refresh.run;
        let answer = match keeping.refresh(account, refresh).await {
            Refreshed::Kept { copy, .. } => (RefreshOutcome::Kept, Some(copy)),
            Refreshed::Stale => (RefreshOutcome::Stale, None),
            Refreshed::Refused => (RefreshOutcome::Refused, None),
        };
        if link.refresh_ack(run, answer).is_err() {
            tracing::info!(job = "runner", "a refreshAck found no channel");
        }
    }
}

impl Keeping {
    /// What became of one refresh by a run of `account`. A fault of the store gives `refused`: the hub keeps its copy.
    pub async fn refresh(&self, account: AgentAccountId, refresh: Refresh) -> Refreshed {
        let Refresh {
            program,
            copy,
            sign_in,
            ..
        } = refresh;
        let Some(sign_in) = plain(&sign_in) else {
            return Refreshed::Refused;
        };
        self.keep((account, from_channel(program)), copy, &sign_in)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(job = "runner", fault = %error, "a refreshed sign-in was not kept");
                Refreshed::Refused
            })
    }

    async fn keep(
        &self,
        (account, program): (AgentAccountId, Program),
        copy: u64,
        sign_in: &SignIn,
    ) -> Result<Refreshed, Error> {
        let now = self.clock.now();
        let mut tx = self.db.begin().await?;
        let refreshed =
            sign_ins::refresh(&mut tx, (&self.vault, sign_in), (account, program, copy)).await?;
        if let Refreshed::Kept { device, copy } = refreshed {
            let entry = sign_ins::refreshed_entry((account, program), (device, copy));
            Trail::new(&self.bus, (Operator::hub(), HUB_CLIENT), now)
                .write(&mut tx, entry)
                .await
                .map_err(Error::Audit)?;
        }
        tx.commit().await?;
        Ok(refreshed)
    }
}

/// The sign-in of a refresh as the hub keeps it: one JSON object of 1 byte to 64 KiB (K8 Section
/// 14.4 step 6). The runner checked it too; the hub does not trust that check.
fn plain(sign_in: &secret::SignIn) -> Option<SignIn> {
    let bytes = sign_in.expose();
    if !secret::one_object(bytes) {
        return None;
    }
    SignIn::new(bytes.to_vec()).ok()
}
