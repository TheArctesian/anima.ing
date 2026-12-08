//! Remote operations on the threads of nodes. Mutation input comes from stdin, outside shell
//! arguments. Each is for a person login, except a prompt and a stop: a key of scope WRITE may
//! send those (OD-THR152 A). An answer stays person only.

use std::io::Read as _;

use graphql_client::GraphQLQuery;
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    failure::Failure,
    hub::{Hub, scalars::DateTime, token::TokenKind},
    invocation::Invocation,
};

macro_rules! operations {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(GraphQLQuery)]
        #[graphql(
            schema_path = "schema.graphql",
            query_path = "src/agents/remote_threads.graphql",
            response_derives = "Serialize",
            variables_derives = "Deserialize"
        )]
        struct $name;
    )+};
}

operations!(
    RemoteTargets,
    RemoteLaunchResult,
    RemoteCommandResult,
    RemoteControl,
    RemoteStart,
    RemotePrompt,
    RemoteAnswer,
    RemoteStop,
);

#[derive(Debug, clap::Subcommand)]
pub enum RemoteCommand {
    /// Show currently advertised device, project, folder and program pairs.
    Targets,
    /// Look up a launch and its first command ID.
    LaunchResult { launch: String },
    /// Look up the receipt of a delivered or pending command.
    CommandResult { command: String },
    /// Read the current control offer of a connected thread.
    Control { thread: String },
    /// Start a thread and reserve its first prompt. Read `AgentThreadStartInput` JSON from stdin.
    Start,
    /// Send a prompt. Read `AgentThreadPromptInput` JSON from stdin.
    Prompt,
    /// Answer the exact live request. Read `AgentThreadAnswerInput` JSON from stdin.
    Answer,
    /// Stop a thread. With `--thread`, the hub stops what runs now (R-NEW-codev6k); without
    /// it, read `AgentThreadStopInput` JSON from stdin.
    Stop(StopArgs),
}

impl RemoteCommand {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = if matches!(self, Self::Prompt | Self::Stop(_)) {
            invocation.hub()?
        } else {
            person_hub(invocation)?
        };
        match self {
            Self::Targets => print(
                invocation,
                &hub.run::<RemoteTargets>(remote_targets::Variables)
                    .await?
                    .agent_thread_start_targets,
            ),
            Self::LaunchResult { launch } => print(
                invocation,
                &hub.run::<RemoteLaunchResult>(remote_launch_result::Variables { launch })
                    .await?
                    .agent_thread_launch,
            ),
            Self::CommandResult { command } => print(
                invocation,
                &hub.run::<RemoteCommandResult>(remote_command_result::Variables { command })
                    .await?
                    .agent_thread_command,
            ),
            Self::Control { thread } => print(
                invocation,
                &hub.run::<RemoteControl>(remote_control::Variables { thread })
                    .await?
                    .agent_thread_control,
            ),
            Self::Start => print(
                invocation,
                &hub.run::<RemoteStart>(remote_start::Variables { input: read()? })
                    .await?
                    .start_agent_thread,
            ),
            Self::Prompt => print(
                invocation,
                &hub.run::<RemotePrompt>(remote_prompt::Variables { input: read()? })
                    .await?
                    .send_agent_thread_prompt,
            ),
            Self::Answer => print(
                invocation,
                &hub.run::<RemoteAnswer>(remote_answer::Variables { input: read()? })
                    .await?
                    .answer_agent_thread_request,
            ),
            Self::Stop(args) => print(invocation, &args.run(&hub).await?),
        }
    }
}

impl StopArgs {
    async fn run(self, hub: &Hub) -> Result<serde_json::Value, Failure> {
        match self.thread {
            Some(thread) => {
                stop(
                    hub,
                    self.command.unwrap_or_else(new_command),
                    thread,
                    self.end,
                )
                .await
            }
            None => encoded(
                &hub.run::<RemoteStop>(remote_stop::Variables { input: read()? })
                    .await?
                    .stop_agent_thread,
            ),
        }
    }
}

/// Sends `prompt` to `thread` as the command `command` (OD-THR152 A).
///
/// # Errors
/// The hub's refusal.
pub(crate) async fn prompt(
    hub: &Hub,
    command: String,
    thread: String,
    prompt: String,
) -> Result<serde_json::Value, Failure> {
    let input = remote_prompt::AgentThreadPromptInput {
        command,
        thread,
        prompt,
    };
    let receipt = hub
        .run::<RemotePrompt>(remote_prompt::Variables { input })
        .await?
        .send_agent_thread_prompt;
    encoded(&receipt)
}

#[derive(Debug, clap::Args)]
pub struct StopArgs {
    /// The ID of the thread; the hub stops the turn that runs now.
    #[arg(long)]
    thread: Option<String>,
    /// End the process of the thread, not only its turn.
    #[arg(long, requires = "thread")]
    end: bool,
    /// A UUID for this stop, to retry it; left out, a new one.
    #[arg(long, requires = "thread")]
    command: Option<String>,
}

/// A new command ID.
pub(crate) fn new_command() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Stops `thread` as the command `command`: its turn, or its process when `end` (OD-THR152 A,
/// R-NEW-codev6k). The hub takes the target from the live offer; no process ID is needed.
///
/// # Errors
/// The hub's refusal: `target_stale` when the thread runs nothing that it can stop.
pub(crate) async fn stop(
    hub: &Hub,
    command: String,
    thread: String,
    end: bool,
) -> Result<serde_json::Value, Failure> {
    let kind = if end {
        remote_stop::AgentThreadStopKind::end
    } else {
        remote_stop::AgentThreadStopKind::interrupt
    };
    let input = remote_stop::AgentThreadStopInput {
        command,
        thread,
        target: None,
        kind: Some(kind),
    };
    let receipt = hub
        .run::<RemoteStop>(remote_stop::Variables { input })
        .await?
        .stop_agent_thread;
    encoded(&receipt)
}

/// `value` as JSON.
///
/// # Errors
/// [`Failure::Write`] when it cannot be encoded.
pub(crate) fn encoded(value: &impl Serialize) -> Result<serde_json::Value, Failure> {
    serde_json::to_value(value).map_err(|_| Failure::Write {
        reason: "Could not encode the remote thread receipt.".to_owned(),
    })
}

fn person_hub(invocation: &Invocation) -> Result<Hub, Failure> {
    let hub = invocation.hub()?;
    if hub
        .token()
        .is_some_and(|token| token.kind() == TokenKind::ApiKey)
    {
        return Err(Failure::Forbidden {
            message: "Remote thread operations require a person login.".to_owned(),
            hint: None,
        });
    }
    Ok(hub)
}

fn read<T: DeserializeOwned>() -> Result<T, Failure> {
    const LIMIT: u64 = 512 * 1024;
    let mut bytes = zeroize::Zeroizing::new(Vec::new());
    let refused = || Failure::Input {
        what: "remote thread input".to_owned(),
        reason: "expected one bounded JSON object on standard input".to_owned(),
    };
    let length = std::io::stdin()
        .lock()
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| refused())?;
    if u64::try_from(length).map_or(true, |length| length > LIMIT) {
        return Err(refused());
    }
    serde_json::from_slice(&bytes).map_err(|_| refused())
}

fn print(invocation: &Invocation, value: &impl Serialize) -> Result<(), Failure> {
    invocation.output.raw(&encoded(value)?)
}
