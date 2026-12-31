//! `POST /work/v1/thread-tools`: the tools of a run that leads a workstream (K10 Section 6.5 E).
//! This file reads a request, finds the run of the thread and writes an answer. The tools and
//! their rules are of the port [`ThreadTools`], which the wiring fills, so that `metrics` imports
//! neither `bots` nor `workstreams` (K3). Nothing here logs a name, an argument or an answer
//! (LOG-007).

use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    Extension,
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse as _, Response},
};
use daemon_core::wire::RefusalCode;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{DaemonState, Error, Holder, busy, refusals, remote, within};
use crate::{fleet::events::ClientAddr, ids::DeviceId};

/// The path of the route, as each signature names it (K10 Section 15.5).
pub(super) const PATH: &str = "/work/v1/thread-tools";
const REQUEST_LIMIT: usize = 64 * 1024;

/// What the thread of a run asks. It is text of an agent, so it has no `Debug`.
pub enum ToolAsk {
    List,
    Call {
        name: String,
        arguments: Option<Value>,
    },
}

/// The run that `launch` started on `device`, with the runner UUID of its thread.
#[derive(Clone, Copy, Debug)]
pub struct ToolRun {
    pub launch: Uuid,
    pub thread: Uuid,
    pub device: DeviceId,
}

pub enum ToolAnswer {
    /// The thread is not of a run that has tools now.
    Unknown,
    /// The run called too often.
    TooMany,
    /// The object with the member `tools`.
    Tools(Value),
    Said {
        content: String,
        refused: bool,
    },
}

/// The run of a bot had a call that failed; the owner of the tools has written why to the log.
#[derive(Debug, thiserror::Error)]
#[error("the tools of a run did not answer")]
pub struct ToolsFailed;

/// The tools of one launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchTools {
    /// An ordinary start, with no tools.
    None,
    /// The value of the member `tools` of the item.
    Give(&'static str),
    /// The hub started it for a workstream that is gone: it never starts (WKS-050).
    Gone,
}

impl LaunchTools {
    pub(in crate::fleet::metrics::ingest) const fn word(self) -> Option<&'static str> {
        match self {
            Self::Give(word) => Some(word),
            Self::None | Self::Gone => None,
        }
    }
}

/// What the claim and the route ask of the owner of the tools (`routing::lead_tools`).
#[async_trait]
pub trait ThreadTools: Send + Sync {
    /// The tools of the claimed item of `launch`.
    async fn of_launch(
        &self,
        conn: &mut PgConnection,
        launch: Uuid,
    ) -> Result<LaunchTools, ToolsFailed>;

    /// Answers what `run` asks, from the address `client`.
    async fn answer(
        &self,
        run: ToolRun,
        client: ClientAddr,
        ask: ToolAsk,
    ) -> Result<ToolAnswer, ToolsFailed>;
}

/// The value that the hub's router layers on the daemon routes.
pub(in crate::fleet::metrics::ingest) type Tools = Arc<dyn ThreadTools>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Body {
    device: Uuid,
    thread: Uuid,
    list: Option<bool>,
    call: Option<Call>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    name: String,
    arguments: Option<Value>,
}

impl Body {
    /// Exactly one of the two kinds.
    fn ask(self) -> Option<ToolAsk> {
        match (self.list, self.call) {
            (Some(true), None) => Some(ToolAsk::List),
            (None, Some(Call { name, arguments })) => Some(ToolAsk::Call { name, arguments }),
            _ => None,
        }
    }
}

pub(super) async fn serve(
    State(state): State<DaemonState>,
    tools: Option<Extension<Tools>>,
    inbound: Request,
) -> Response {
    within(state.deadlines.answer, async {
        let limits = (PATH, REQUEST_LIMIT);
        let (holder, body, client) = match super::request::<Body>(&state, inbound, limits).await {
            Ok(request) => request,
            Err(error) => return error.into_response(),
        };
        if body.device != Uuid::from(holder.device) {
            return refusals::answer(RefusalCode::WrongDevice);
        }
        let thread = body.thread;
        let Some(ask) = body.ask() else {
            return refusals::answer(RefusalCode::Malformed);
        };
        let Some(Extension(tools)) = tools else {
            return unknown();
        };
        let Some(_call) = state.turns.tool_call(holder.device) else {
            return busy();
        };
        let Some(_turn) = state.turns.tool_request().await else {
            return busy();
        };
        let launch = match launch_of(&state, &holder, thread).await {
            Ok(Some(launch)) => launch,
            Ok(None) => return unknown(),
            Err(error) => return super::response(&error),
        };
        let run = ToolRun {
            launch,
            thread,
            device: holder.device,
        };
        match tools.answer(run, client, ask).await {
            Ok(answer) => shown(answer),
            Err(ToolsFailed) => busy(),
        }
    })
    .await
}

/// The launch whose holder reserved `thread`, when the token of the daemon still holds. This
/// transaction ends before the call begins: a call holds no lock of a device while it waits for
/// its workstream.
async fn launch_of(
    state: &DaemonState,
    holder: &Holder,
    thread: Uuid,
) -> Result<Option<Uuid>, Error> {
    let (mut tx, _) = holder.locked(state).await?;
    let owner = holder.owner(&mut tx).await?;
    let launch = remote::launch_of_runner(&mut tx, owner, thread).await?;
    tx.commit().await?;
    Ok(launch)
}

/// One answer for each cause, so that it does not say which one it was.
fn unknown() -> Response {
    super::response(&Error::Refused("THREAD_UNKNOWN"))
}

fn shown(answer: ToolAnswer) -> Response {
    match answer {
        ToolAnswer::Unknown => unknown(),
        ToolAnswer::TooMany => super::response(&Error::Refused("RATE_LIMITED")),
        ToolAnswer::Tools(tools) => refusals::json(StatusCode::OK, &tools),
        ToolAnswer::Said { content, refused } => refusals::json(
            StatusCode::OK,
            &json!({ "content": content, "refused": refused }),
        ),
    }
}
