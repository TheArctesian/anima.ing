//! The start of an agent for a piece of a workstream, on a computer that the hub picks (WKS-052,
//! WKS-053). The agent runs with the program and the model of the bot that leads. The lead gives only
//! what the piece needs, so no word of it is a computer, a folder, a program or a mode.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::{offering, takes};
use crate::{
    fleet::{
        agent_threads::{
            self, MutationPace,
            any_device::{self, Candidate, Machine},
            remote::{self, Owner},
        },
        bots::{
            Error,
            model::Bot,
            runs::{choice, node},
            schedule::Nodes,
            store,
            trail::HUB_CLIENT,
        },
        devices::{self, OperatingSystem},
        events::Operator,
    },
    ids::{BotId, DeviceId, ProjectId},
};

/// The system that a piece needs of its computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Macos,
    Linux,
}

/// The computer that the hub picked, with what it starts there.
pub struct Spot {
    bot: Bot,
    device: DeviceId,
    folder: String,
}

impl Spot {
    #[must_use]
    pub const fn device(&self) -> DeviceId {
        self.device
    }
}

/// What the queue of the computer said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Queued {
    Yes,
    /// The computer cannot take it now, and nothing was started.
    No,
    /// The hub cannot say it: [`launched`] says it later.
    Unknown,
}

/// What became of a launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launched {
    /// It waits for its computer.
    Waits,
    /// It has a thread; `began` when that thread had a turn or is at work.
    Thread { id: Uuid, began: bool },
    /// It ended with no thread.
    Failed,
    /// The hub has no such launch.
    Unknown,
}

/// The starts of the agents of pieces on this hub.
pub struct PieceStarts {
    pool: PgPool,
    nodes: Arc<dyn Nodes>,
    pace: MutationPace,
}

impl PieceStarts {
    #[must_use]
    pub fn new(pool: PgPool, nodes: Arc<dyn Nodes>) -> Self {
        Self {
            pool,
            nodes,
            pace: MutationPace::default(),
        }
    }

    /// The least busy computer that offers a folder of `project` for the program of `lead`, has the
    /// system that the piece `needs`, takes work and is not at its limit (THR-291); `None` when there
    /// is none, or no such bot.
    ///
    /// # Errors
    /// `Database` or `Unreadable`.
    pub async fn pick(
        &self,
        (lead, project): (BotId, ProjectId),
        needs: Option<System>,
        now: DateTime<Utc>,
    ) -> Result<Option<Spot>, Error> {
        let bot = store::get(&mut *self.pool.acquire().await?, lead, false).await?;
        let Some(mut bot) = bot else {
            return Ok(None);
        };
        // The folder is one of the project of the piece, which can be a different one than the bot's.
        bot.definition.project = project;
        let nodes = offering(&self.pool, &bot).await?;
        let devices: Vec<DeviceId> = nodes.iter().map(|(device, _)| *device).collect();
        let loads = agent_threads::active_threads(&self.pool, &devices).await?;
        let mut candidates = Vec::new();
        for (device, folder) in nodes {
            let can_take = self.has(device, needs).await
                && takes(self.nodes.as_ref(), &bot, (device, &folder), now).await;
            candidates.push(Candidate {
                load: loads.get(&device).copied().unwrap_or(0),
                last_run: None,
                machine: Machine::Node { device, folder },
                can_take,
            });
        }
        Ok(match any_device::pick(&candidates) {
            Some(Machine::Node { device, folder }) => Some(Spot {
                device: *device,
                folder: folder.clone(),
                bot,
            }),
            _ => None,
        })
    }

    /// Whether `device` has the system that a piece `needs`. A device that cannot be read has not.
    async fn has(&self, device: DeviceId, needs: Option<System>) -> bool {
        let Some(needs) = needs else {
            return true;
        };
        let needs = match needs {
            System::Macos => OperatingSystem::Macos,
            System::Linux => OperatingSystem::Linux,
        };
        let read = devices::get(&self.pool, device).await;
        read.is_ok_and(|device| device.os == needs)
    }

    /// Queues the agent of a piece as the unattended launch `launch`, with no tools of a lead.
    pub async fn queue(&self, launch: Uuid, spot: &Spot, prompt: String) -> Queued {
        let Ok(mut conn) = self.pool.acquire().await else {
            return Queued::No;
        };
        let Ok(account) = remote::operator(&mut conn).await else {
            return Queued::No;
        };
        drop(conn);
        let owner = Owner {
            account,
            device: spot.device.into(),
        };
        let request = node::request(&spot.bot, launch, &spot.folder, prompt);
        let actor = ((Operator::hub(), HUB_CLIENT), &self.pace);
        match remote::start(&self.pool, owner, request, actor).await {
            Ok(_) => Queued::Yes,
            Err(remote::Error::Database(_)) => Queued::Unknown,
            Err(_) => Queued::No,
        }
    }
}

/// Whether the prompt of an agent of a piece can be sent.
#[must_use]
pub fn piece_prompt_fits(prompt: &str) -> bool {
    remote::valid_prompt(prompt)
}

/// What became of the launch of an agent of a piece.
///
/// # Errors
/// `Database`, also when the hub has no operator account.
pub async fn launched(pool: &PgPool, launch: Uuid) -> Result<Launched, Error> {
    let account = remote::operator(&mut *pool.acquire().await?).await;
    let account = account.map_err(|_| sqlx::Error::RowNotFound)?;
    if let Some(thread) = remote::launch_thread(pool, account, launch).await? {
        let began = agent_threads::began(pool, thread).await?;
        return Ok(Launched::Thread { id: thread, began });
    }
    if remote::never_dispatched(pool, account, launch).await? {
        return Ok(Launched::Failed);
    }
    Ok(match remote::launch_receipt(pool, account, launch).await {
        Ok(receipt) if choice::ended_on_node(receipt.state, receipt.binding) => Launched::Failed,
        Err(remote::Error::Refused("LAUNCH_UNKNOWN")) => Launched::Unknown,
        Ok(_) | Err(_) => Launched::Waits,
    })
}
