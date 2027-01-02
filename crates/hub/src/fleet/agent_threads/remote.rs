//! Remote Code launch and command admission (K10 Section 6.5).

mod admission;
mod attempt;
pub(in crate::fleet) use attempt::{profiles, tools};
mod audit;
mod commands;
mod control;
pub(in crate::fleet) mod files;
mod grant;
pub(in crate::fleet) mod hub;
mod model;
mod pace;
mod store;
mod sweep;

pub(in crate::fleet) use admission::{launch_receipt, offered, start, targets, threads_here};
pub(in crate::fleet) use attempt::{
    Abilities, candidate, claim, dispatch, evidence, launch_of_runner, never_dispatched, never_ran,
    refuse_unclaimed, replace_targets, report,
};
pub(in crate::fleet) use audit::Actor;
pub(crate) use commands::Stopping;
pub(in crate::fleet::agent_threads) use commands::stop;
pub(in crate::fleet) use commands::{Payload, admit, command_receipt, poll, result, valid_prompt};
pub(in crate::fleet) use control::{control, upload};
pub(crate) use hub::HubPlace;
pub(in crate::fleet) use model::*;
pub(in crate::fleet) use pace::Caller;
pub(crate) use pace::MutationPace;

#[derive(Debug, thiserror::Error)]
pub(in crate::fleet) enum Error {
    #[error("{0}")]
    Refused(&'static str),
    #[error("remote thread store error")]
    Database(#[from] sqlx::Error),
    #[error("work state error")]
    Jobs(crate::work::jobs::Error),
    #[error("remote thread audit error")]
    Audit(crate::fleet::events::Error),
    #[error("remote thread wire error")]
    Encoding(#[from] serde_json::Error),
}

impl Error {
    fn malformed() -> Self {
        Self::Refused("MALFORMED")
    }
}

pub(in crate::fleet::agent_threads) use attempt::{may_run, published};
pub(in crate::fleet) use store::{
    clear_offers, launch_place, launch_thread, local_models, operator, takes_work_now,
};
pub(in crate::fleet::agent_threads) use sweep::sweep;
