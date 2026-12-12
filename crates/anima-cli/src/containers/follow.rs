//! The foreground operator reader. A dropped page request reuses its last cursor.

use std::{io::IsTerminal as _, time::Duration};

use graphql_client::QueryBody;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{
    failure::{Failure, exit},
    hub::{Hub, HubError, TokenKind},
    invocation::Invocation,
};

const PAGE: &str = include_str!("../../../hub/src/routing/graphql/container-follow.graphql");
const START: &str = "mutation StartContainerFollow($device: ID!, $container: ID!, $request: ID!, $tail: Int!) {
  startContainerFollow(deviceId: $device, containerId: $container, requestId: $request, tail: $tail) {
    followId deviceId containerId state expiresAt reason
  }
}";
const STATUS: &str = "query ContainerFollowStatus($request: ID!) {
  containerFollowStatus(requestId: $request) { followId deviceId containerId state expiresAt reason }
}";
const STOP: &str = "mutation StopContainerFollow($id: ID!) {
  stopContainerFollow(followId: $id) { state }
}";
const PAGE_DELAY: Duration = Duration::from_secs(2);
const REQUEST_WAIT: Duration = Duration::from_secs(4);
const RECONNECT: Duration = Duration::from_secs(16);

#[derive(Debug, clap::Args)]
pub struct FollowArgs {
    /// The device ID or exact name.
    #[arg(required_unless_present = "status")]
    device: Option<String>,
    /// The full 64-character lowercase Docker container identifier.
    #[arg(required_unless_present = "status")]
    container: Option<String>,
    /// Number of initial lines, from 0 to 1000.
    #[arg(long, short, value_parser = clap::value_parser!(u16).range(0..=1000), conflicts_with = "status")]
    tail: Option<u16>,
    /// Read the safe receipt of an earlier start using its printed request ID.
    #[arg(long, conflicts_with_all = ["device", "container"])]
    status: Option<Uuid>,
}

#[derive(Clone, Copy, Deserialize, serde::Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum State {
    Pending,
    Following,
    Ended,
    Unavailable,
}

impl State {
    const fn words(self) -> &'static str {
        match self {
            Self::Pending => "Waiting for the machine",
            Self::Following => "Following",
            Self::Ended => "Ended",
            Self::Unavailable => "Unavailable",
        }
    }
}

#[derive(Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Receipt {
    follow_id: Uuid,
    device_id: String,
    container_id: String,
    state: State,
    expires_at: String,
    reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    receipt: Receipt,
    entries: Vec<Entry>,
    gap: Option<Gap>,
    next_cursor: Option<Zeroizing<String>>,
}

#[derive(Deserialize)]
struct Entry {
    sequence: String,
    text: Zeroizing<String>,
    cut: bool,
}

#[derive(Deserialize)]
struct Gap {
    reason: String,
}

impl FollowArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        if hub.declares_agent()
            || !hub
                .token()
                .is_some_and(|token| token.kind() == TokenKind::Login)
        {
            return Err(Failure::Forbidden {
                message: "Container log follow needs an operator sign-in.".to_owned(),
                hint: None,
            });
        }
        if let Some(request) = self.status {
            let found = status(&hub, request).await?.ok_or_else(unavailable)?;
            return invocation.output.data(&found, |receipt| {
                let mut table = crate::output::Table::record();
                table.pair("Follow", receipt.follow_id.to_string());
                table.pair("State", receipt.state.words());
                table.pair("Expires", receipt.expires_at.as_str());
                if let Some(reason) = &receipt.reason {
                    table.pair("Outcome", reason.as_str());
                }
                table
            });
        }
        self.show_live(&hub, invocation).await
    }

    async fn show_live(self, hub: &Hub, invocation: &Invocation) -> Result<(), Failure> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Start {
            start_container_follow: Receipt,
        }
        if invocation.output.json() || !std::io::stdout().is_terminal() {
            return Err(Failure::Usage {
                message: "Follow opens raw logs in an operator terminal.".to_owned(),
                hint: None,
            });
        }
        let (Some(device), Some(container)) = (self.device, self.container) else {
            return Err(Failure::missing("An exact device and container", "--help"));
        };
        if container.len() != 64 || !super::logs::is_identifier(&container) {
            return Err(Failure::Usage {
                message: "Enter the full lowercase Docker container ID.".to_owned(),
                hint: None,
            });
        }
        let device = crate::devices::get::resolve(hub, &device).await?;
        let request = Uuid::new_v4();
        invocation
            .output
            .note(&format!("Follow request {request}. Press Ctrl-C to stop."));
        let start = body(
            "StartContainerFollow",
            START,
            json!({
                "device": device, "container": container, "request": request, "tail": self.tail.unwrap_or(200),
            }),
        );
        let receipt = match hub.send::<_, Start>(&start).await {
            Ok(started) => started.start_container_follow,
            Err(HubError::Unreachable { .. }) => {
                status(hub, request).await?.ok_or_else(unavailable)?
            }
            Err(error) => return Err(error.into()),
        };
        if receipt.device_id != device || receipt.container_id != container {
            return Err(unavailable());
        }
        let interrupted = tokio::signal::ctrl_c();
        let result = tokio::select! {
            _ = interrupted => Ok(()),
            result = stream(hub, invocation, &receipt) => result,
        };
        let request = body(
            "StopContainerFollow",
            STOP,
            json!({ "id": receipt.follow_id }),
        );
        let _ = tokio::time::timeout(REQUEST_WAIT, hub.send::<_, Value>(&request)).await;
        result
    }
}

async fn status(hub: &Hub, request: Uuid) -> Result<Option<Receipt>, HubError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Status {
        container_follow_status: Option<Receipt>,
    }
    let result: Status = hub
        .send(&body(
            "ContainerFollowStatus",
            STATUS,
            json!({ "request": request }),
        ))
        .await?;
    Ok(result.container_follow_status)
}

async fn stream(hub: &Hub, invocation: &Invocation, receipt: &Receipt) -> Result<(), Failure> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Reply {
        page_container_follow: Option<Page>,
    }
    let mut cursor: Option<Zeroizing<String>> = None;
    let mut last = 0;
    let mut answered = tokio::time::Instant::now();
    loop {
        let request = body(
            "ContainerFollowPage",
            PAGE,
            json!({
                "followId": receipt.follow_id,
                "after": cursor.as_deref().map(String::as_str),
            }),
        );
        let answer = tokio::time::timeout(REQUEST_WAIT, hub.send::<_, Reply>(&request)).await;
        match answer {
            Ok(Ok(reply)) => {
                answered = tokio::time::Instant::now();
                let page = reply.page_container_follow.ok_or_else(unavailable)?;
                if page.receipt.follow_id != receipt.follow_id
                    || page.receipt.device_id != receipt.device_id
                    || page.receipt.container_id != receipt.container_id
                {
                    return Err(unavailable());
                }
                if let Some(gap) = page.gap {
                    let message = match gap.reason.as_str() {
                        "RETENTION" => "Earlier follow lines have expired.",
                        "SOURCE_DROPPED" => "The source reported a gap in this follow.",
                        _ => "The source reset and could not resume this follow.",
                    };
                    invocation.output.note(message);
                }
                write_entries(invocation, page.entries, &mut last)?;
                cursor = page.next_cursor.or(cursor);
                if matches!(page.receipt.state, State::Ended | State::Unavailable) {
                    return Err(unavailable());
                }
            }
            Ok(Err(HubError::Unreachable { .. })) | Err(_) if answered.elapsed() < RECONNECT => {}
            Ok(Err(error)) => return Err(error.into()),
            Err(_) => return Err(unavailable()),
        }
        tokio::time::sleep(PAGE_DELAY).await;
    }
}

fn write_entries(
    invocation: &Invocation,
    entries: Vec<Entry>,
    last: &mut u64,
) -> Result<(), Failure> {
    for entry in entries {
        let sequence = entry.sequence.parse().map_err(|_| unavailable())?;
        if sequence <= *last {
            continue;
        }
        invocation.output.file(&entry.text)?;
        if entry.cut {
            invocation.output.file(" [line cut]")?;
        }
        invocation.output.file("\n")?;
        *last = sequence;
    }
    Ok(())
}

fn body(operation_name: &'static str, query: &'static str, variables: Value) -> QueryBody<Value> {
    QueryBody {
        variables,
        query,
        operation_name,
    }
}

fn unavailable() -> Failure {
    Failure::Ended {
        message: "The follow ended or could not be resumed.".to_owned(),
        status: exit::UNAVAILABLE,
    }
}
