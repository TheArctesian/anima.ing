//! Authenticated K10 communication with the holder of a remotely started thread.

use std::time::Duration;

use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use chrono::{DateTime, Utc};
use daemon_core::device_key::Subject;
use daemon_core::wire::{DaemonToken, RefusalCode};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::json;
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use super::super::{
    admission::Stop,
    credential, device_key, refusals,
    routes::{DaemonState, busy, client_of, read_body, unmounted, within},
    store,
};
use crate::{
    fleet::{
        agent_threads::remote::{self, DispatchDecision, Error, Owner},
        devices::{self, MetricsSource},
        events::{ClientAddr, Operator},
    },
    ids::DeviceId,
};

/// The paths of the routes, as each signature names them (K10 Section 15.5).
const DISPATCH: &str = "/work/v1/thread-dispatch";
const EVIDENCE: &str = "/work/v1/thread-launch-evidence";
const CONTROL: &str = "/work/v1/thread-control";
const COMMANDS: &str = "/work/v1/commands";
const COMMAND_RESULT: &str = "/work/v1/command-result";

mod profile;
mod tools;

pub(super) use tools::Tools;
pub use tools::{LaunchTools, ThreadTools, ToolAnswer, ToolAsk, ToolRun, ToolsFailed};

pub(super) fn routes() -> Router<DaemonState> {
    Router::new()
        .route(profile::PATH, post(profile::serve))
        .route(tools::PATH, post(tools::serve))
        .route(DISPATCH, post(dispatch))
        .route(EVIDENCE, post(evidence))
        .route(CONTROL, post(control))
        .route(COMMANDS, post(commands))
        .route(COMMAND_RESULT, post(command_result))
}

pub(super) struct Holder {
    pub device: DeviceId,
    pub token: DaemonToken,
}

impl Holder {
    pub(super) async fn locked<'a>(
        &self,
        state: &'a DaemonState,
    ) -> Result<(Transaction<'a, Postgres>, DateTime<Utc>), Error> {
        let mut tx = state.db.begin().await?;
        match devices::lock_metrics_source(&mut tx, self.device).await {
            Ok(MetricsSource::Daemon) => {}
            Ok(_) | Err(devices::Error::NotFound(_)) => {
                return Err(Error::Refused("TOKEN_REFUSED"));
            }
            Err(devices::Error::Database(error)) => return Err(error.into()),
            Err(_) => return Err(Error::Refused("UNAVAILABLE")),
        }
        if !store::lock_token(&mut tx, self.device, self.token.hash(), state.clock.now()).await? {
            return Err(Error::Refused("TOKEN_REFUSED"));
        }
        let at = sqlx::query_scalar("SELECT clock_timestamp()")
            .fetch_one(&mut *tx)
            .await?;
        Ok((tx, at))
    }

    pub(super) async fn owner(&self, conn: &mut PgConnection) -> Result<Owner, Error> {
        Ok(Owner {
            account: remote::operator(conn).await?,
            device: self.device.into(),
        })
    }
}

enum EdgeError {
    Unmounted,
    Busy,
    Refused(RefusalCode),
}

impl IntoResponse for EdgeError {
    fn into_response(self) -> Response {
        match self {
            Self::Unmounted => unmounted(),
            Self::Busy => busy(),
            Self::Refused(code) => refusals::answer(code),
        }
    }
}

async fn holder(state: &DaemonState, headers: &HeaderMap) -> Result<Holder, EdgeError> {
    let token = credential::bearer(headers).ok_or(EdgeError::Refused(RefusalCode::TokenRefused))?;
    let device = credential::authenticate(&state.db, &token, state.clock.now())
        .await
        .map_err(|_| EdgeError::Busy)?
        .ok_or(EdgeError::Refused(RefusalCode::TokenRefused))?;
    Ok(Holder { device, token })
}

/// The holder, then the body of at most `limit` bytes, signed for the route `path` by the
/// `confirmed` key of the holder (K10 Sections 15.5 and 15.8).
async fn request<T: DeserializeOwned>(
    state: &DaemonState,
    request: Request,
    (path, limit): (&str, usize),
) -> Result<(Holder, T, ClientAddr), EdgeError> {
    let client = client_of(&request).ok_or(EdgeError::Unmounted)?;
    let address = state.turns.address(client.0).ok_or(EdgeError::Busy)?;
    let (parts, body) = request.into_parts();
    let holder = holder(state, &parts.headers).await?;
    drop(address);
    let bytes = read_body(state, &parts.headers, body, limit)
        .await
        .map_err(EdgeError::Refused)?;
    let subject = Subject::Body(&bytes);
    device_key::required(
        state,
        (&parts.headers, subject),
        (holder.device, path),
        state.clock.now(),
    )
    .await
    .map_err(|stop| match stop {
        Stop::Refused(code, _) => EdgeError::Refused(code),
        Stop::Failed(_) | Stop::Busy => EdgeError::Busy,
    })?;
    let body =
        serde_json::from_slice(&bytes).map_err(|_| EdgeError::Refused(RefusalCode::Malformed))?;
    Ok((holder, body, client))
}

pub(super) fn response(error: &Error) -> Response {
    let Error::Refused(code) = error else {
        return busy();
    };
    let status = match *code {
        "TOKEN_REFUSED" => StatusCode::UNAUTHORIZED,
        "WORK_OFF" | "WRONG_DEVICE" => StatusCode::FORBIDDEN,
        "NOT_HOLDER" | "LAUNCH_CONFLICT" | "CONTROL_REVISION_CONFLICT" | "target_unavailable" => {
            StatusCode::CONFLICT
        }
        "LAUNCH_UNKNOWN" | "COMMAND_UNKNOWN" | "THREAD_NOT_FOUND" | "THREAD_UNKNOWN" => {
            StatusCode::NOT_FOUND
        }
        "RATE_LIMITED" => StatusCode::TOO_MANY_REQUESTS,
        "MALFORMED" => StatusCode::BAD_REQUEST,
        _ => StatusCode::SERVICE_UNAVAILABLE,
    };
    refusals::json(status, &json!({"error": code}))
}

macro_rules! endpoint {
    ($name:ident, $path:expr, $limit:expr, |$conn:ident, $owner:ident, $body:ident, $at:ident, $client:ident| $run:block) => {
        async fn $name(State(state): State<DaemonState>, inbound: Request) -> Response {
            within(state.deadlines.answer, async {
                let (holder, $body, $client) = match request(&state, inbound, ($path, $limit)).await
                {
                    Ok(request) => request,
                    Err(error) => return error.into_response(),
                };
                let Some(_turn) = state.turns.device(holder.device) else {
                    return busy();
                };
                let Some(_request) = state.turns.request().await else {
                    return busy();
                };
                let outcome: Result<Response, Error> = async {
                    let (mut tx, $at) = holder.locked(&state).await?;
                    let $owner = holder.owner(&mut tx).await?;
                    let $conn = &mut *tx;
                    let answer = $run;
                    tx.commit().await?;
                    Ok(answer)
                }
                .await;
                outcome.unwrap_or_else(|error| response(&error))
            })
            .await
        }
    };
}

endpoint!(
    dispatch,
    DISPATCH,
    4096,
    |conn, owner, body, at, _client| {
        match remote::dispatch(conn, owner, body, at).await? {
            DispatchDecision::Granted(grant) => refusals::json(StatusCode::OK, &grant),
            DispatchDecision::Reconcile(authorization) => {
                let mut body = json!({"error": "NOT_HOLDER"});
                if let Some(authorization) = authorization {
                    body["authorization"] = json!(authorization);
                }
                refusals::json(StatusCode::CONFLICT, &body)
            }
            DispatchDecision::Denied(cause) => response(&Error::Refused(cause)),
        }
    }
);

endpoint!(evidence, EVIDENCE, 4096, |conn, owner, body, at, client| {
    let receipt = remote::evidence(conn, (owner, at), body, (Operator::hub(), client)).await?;
    refusals::json(StatusCode::OK, &receipt)
});

endpoint!(control, CONTROL, 65536, |conn, owner, body, at, _client| {
    remote::upload(conn, owner, body, at).await?;
    StatusCode::NO_CONTENT.into_response()
});

endpoint!(
    command_result,
    COMMAND_RESULT,
    4096,
    |conn, owner, body, at, client| {
        remote::result(conn, (owner, at), body, (Operator::hub(), client)).await?;
        StatusCode::OK.into_response()
    }
);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Poll {
    device: Uuid,
}

async fn commands(State(state): State<DaemonState>, inbound: Request) -> Response {
    let answer = async {
        let files = inbound
            .headers()
            .get("x-anima-native-files")
            .is_some_and(|v| v == "1");
        let (holder, body, _client) = request::<Poll>(&state, inbound, (COMMANDS, 8192))
            .await
            .map_err(IntoResponse::into_response)?;
        if body.device != Uuid::from(holder.device) {
            return Err(refusals::answer(RefusalCode::WrongDevice));
        }
        let Some(_poll) = state.turns.command_poll(holder.device) else {
            return Err(busy());
        };
        let delivered =
            tokio::time::timeout(Duration::from_secs(25), poll_until(&state, &holder, files)).await;
        let Ok(delivered) = delivered else {
            return Ok(StatusCode::NO_CONTENT.into_response());
        };
        let delivered = delivered.map_err(|error| response(&error))?;
        Ok(refusals::json(
            StatusCode::OK,
            &json!({"commands": delivered}),
        ))
    };
    answer.await.unwrap_or_else(|refused| refused)
}

async fn poll_until(
    state: &DaemonState,
    holder: &Holder,
    files: bool,
) -> Result<impl serde::Serialize + use<>, Error> {
    let mut first = true;
    loop {
        let (mut tx, at) = holder.locked(state).await?;
        let owner = holder.owner(&mut tx).await?;
        if first {
            sqlx::query("UPDATE metrics.daemons SET code_poll_at=$2, code_files=$3 WHERE device_id=$1 AND
            (code_poll_at IS NULL OR code_poll_at <= $2::timestamptz - interval '5 seconds' OR code_files <> $3)")
                .bind(owner.device).bind(at).bind(files).execute(&mut *tx).await?;
            first = false;
        }
        let delivered = remote::poll(&mut tx, owner, at, files.then_some(&state.vault)).await?;
        tx.commit().await?;
        if !delivered.is_empty() {
            return Ok(delivered);
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}
