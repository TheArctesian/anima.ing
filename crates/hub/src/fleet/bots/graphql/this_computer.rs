//! A bot placed on the hub of a one-click hub (R-782, task TH220 of agent-threads.md). The node of
//! the same computer serves the place "the hub" there, so the hub keeps the bot as a bot on that
//! node, in the one folder that the node offers for its program and project: its runs then have
//! each gate of a run on a node (it takes work, "Threads may start here", the program installed,
//! signed in and confirmed), and no copy of a sign-in goes to the hub. The device of the bot is
//! set exactly when its place is a node (K2, R-778).

use std::sync::Arc;

use async_graphql::{Context, Result};

use super::error::refused;
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    config::Config,
    fleet::{
        agent_threads::remote::{
            self,
            hub::{self, HubServed},
        },
        bots::{
            definition::Refusal,
            model::{Definition, Place, Program},
        },
    },
};

const NO_FOLDER: Refusal = Refusal {
    field: "place.folder",
    message: "The node of this computer offers no single folder for this program and this \
              project. Choose the node and a folder that it offered.",
};

/// `definition` with the place "the hub" turned into the node of this computer on a one-click
/// hub; each other definition as it came.
///
/// # Errors
/// `UNAVAILABLE` with "`NOT_INSTALLED`: This hub has no runner on this computer." when no daemon of
/// the computer is enrolled; `VALIDATION` when its node offers no single folder; `INTERNAL` when
/// the store fails.
pub(super) async fn placed(ctx: &Context<'_>, definition: Definition) -> Result<Definition> {
    if definition.place != Place::Hub {
        return Ok(definition);
    }
    let daemon = schema_dependency::<Arc<Config>>(ctx)?
        .this_computer_daemon
        .clone();
    let db = pool(ctx)?;
    let device = match hub::hub_served(db, daemon.as_deref())
        .await
        .map_err(internal)?
    {
        HubServed::Runner => return Ok(definition),
        HubServed::NoNode => {
            return Err(coded(
                format!("NOT_INSTALLED: {}", hub::NO_NODE),
                ErrorCode::Unavailable,
            ));
        }
        HubServed::Node(device) => device,
    };
    let mut conn = db.acquire().await.map_err(internal)?;
    let account = remote::operator(&mut conn).await.map_err(internal)?;
    let program = match definition.program {
        Program::ClaudeCode => remote::Program::ClaudeCode,
        Program::Codex => remote::Program::Codex,
    };
    let folder = hub::offered_folder(
        db,
        (account, device.into()),
        (definition.project.into(), program),
    )
    .await
    .map_err(internal)?
    .ok_or_else(|| refused(&[NO_FOLDER]))?;
    Ok(Definition {
        place: Place::Node { device, folder },
        ..definition
    })
}
