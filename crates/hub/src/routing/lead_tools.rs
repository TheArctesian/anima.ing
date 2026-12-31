//! The tools of a lead for the daemon routes (K10 Section 6.5 E, WK4): wiring, because the
//! transport of a node is in `metrics` and the tools are in `workstreams`. This keeps `metrics`
//! from importing `workstreams` (K3), as [`super::sign_in_copies`] does for `bots`.

use std::sync::Arc;

use async_trait::async_trait;
use axum::Extension;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    fleet::{
        bots::runs::PieceStarts,
        events::ClientAddr,
        metrics::{LaunchTools, ThreadTools, ToolAnswer, ToolAsk, ToolRun, ToolsFailed},
    },
    schema::Dependencies,
    work::workstreams::{
        Error,
        lead::runs::{self, Answer, Asked, LeadTools, Leading, Run},
    },
};

/// The one value of the member `tools` of an `agent_thread` item.
const WORKSTREAM: &str = "workstream";

/// Gives the routes of the nodes the tools of the leads of this hub.
pub(super) fn layer(dependencies: &Dependencies) -> Extension<Arc<dyn ThreadTools>> {
    let nodes = dependencies.bot_nodes.clone();
    let starts = PieceStarts::new(dependencies.pool.clone(), nodes);
    Extension(Arc::new(LeadTools::new(
        (dependencies.pool.clone(), starts),
        dependencies.bus.clone(),
        dependencies.clock.clone(),
    )))
}

/// Writes the fixed words of the failure to the log (LOG-007).
fn failed(error: &Error) -> ToolsFailed {
    tracing::warn!(%error, "a call of a lead was not answered");
    ToolsFailed
}

#[async_trait]
impl ThreadTools for LeadTools {
    async fn of_launch(
        &self,
        conn: &mut PgConnection,
        launch: Uuid,
    ) -> Result<LaunchTools, ToolsFailed> {
        let leading = runs::leading(conn, launch).await;
        Ok(match leading.map_err(|error| failed(&error))? {
            Leading::None => LaunchTools::None,
            Leading::Workstream => LaunchTools::Give(WORKSTREAM),
            Leading::Gone => LaunchTools::Gone,
        })
    }

    async fn answer(
        &self,
        run: ToolRun,
        client: ClientAddr,
        ask: ToolAsk,
    ) -> Result<ToolAnswer, ToolsFailed> {
        let run = Run {
            id: run.launch,
            thread: run.thread,
            device: run.device,
        };
        let asked = match ask {
            ToolAsk::List => Asked::Tools,
            ToolAsk::Call { name, arguments } => Asked::Call { name, arguments },
        };
        let answer = self.answer(run, client, asked).await;
        Ok(match answer.map_err(|error| failed(&error))? {
            Answer::Unknown => ToolAnswer::Unknown,
            Answer::TooMany => ToolAnswer::TooMany,
            Answer::Tools(tools) => ToolAnswer::Tools(tools),
            Answer::Said { content, refused } => ToolAnswer::Said { content, refused },
        })
    }
}
