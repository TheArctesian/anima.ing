//! The messages from the hub to the runner (K12 Section 5.1).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{
    login::{Login, LoginCancel, LoginReply},
    values::{Code, Program, RefreshOutcome, RunKind, StopReason, Version},
};
use crate::{
    proof::{Challenge, Proof, base64_bytes},
    secret::{GitToken, Prompt, SignIn, git_token_text, prompt_text, sign_in_base64},
};

#[derive(Serialize, Deserialize)]
pub struct Hello {
    pub protocol: u32,
    #[serde(with = "base64_bytes")]
    pub challenge: Challenge,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Welcome {
    /// Absent when the hub refuses the runner.
    #[serde(
        with = "optional_proof",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub proof: Option<Proof>,
    pub hub_version: Version,
    /// `protocol` when the protocols differ (K12 Section 11).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Code>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Install {
    pub request: Uuid,
    pub program: Program,
}

/// The project folder of a run (THR-271): the `https` address of its repository, its default
/// branch and the branch of the run.
#[derive(Debug, Serialize, Deserialize)]
pub struct Workspace {
    pub repository: String,
    pub base: String,
    pub branch: String,
    /// Present only on an explicit supervised session with a capable runner (TH231).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved: Option<SavedWorkspace>,
}

/// Stable hub identities. No caller-supplied path crosses the channel.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SavedWorkspace {
    pub account: Uuid,
    pub repository: Uuid,
}

/// The git token of a run and the time at which GitHub ends it (OD-THR158).
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Git {
    #[serde(with = "git_token_text")]
    pub token: GitToken,
    pub expires_at: DateTime<Utc>,
}

/// What the bytes of a [`SignInCopy`] are (THR-344).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignInForm {
    /// The login file of the program.
    LoginFile,
    /// An API key of the vendor, which passes [`crate::secret::is_api_key`].
    ApiKey,
}

/// The plain sign-in of a run, the account of the hub that it belongs to (THR-341) and the revision of
/// its value (K12 Section 8).
#[derive(Serialize, Deserialize)]
pub struct SignInCopy {
    pub account: Uuid,
    pub copy: u64,
    pub form: SignInForm,
    #[serde(with = "sign_in_base64")]
    pub bytes: SignIn,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RunLimits {
    pub seconds: u32,
}

/// A run to start (K12 Section 5.4).
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Start {
    pub run: Uuid,
    pub program: Program,
    pub kind: RunKind,
    #[serde(default)]
    pub parent: Option<Uuid>,
    pub access: Code,
    #[serde(with = "prompt_text")]
    pub prompt: Prompt,
    #[serde(default)]
    pub workspace: Option<Workspace>,
    #[serde(default)]
    pub git: Option<Git>,
    pub sign_in: SignInCopy,
    pub limits: RunLimits,
}

/// A command to a run (K10 Section 6.5 D `Delivered`, without `account` and `device`).
#[derive(Serialize)]
pub struct Command {
    pub run: Uuid,
    pub id: Uuid,
    pub payload: Payload,
}

/// What a command carries (K12 Section 7.4). A new git token is typed, so it lives only in a
/// [`GitToken`] that wipes its bytes; each other payload holds the text of a person, so it is never
/// logged and is parsed by the run's own checks.
pub enum Payload {
    /// The kind `git`: the new token of the run and the time at which GitHub ends it (K12 Section
    /// 5.4).
    Git(Git),
    /// `prompt`, `answer` or `stop` of K10 Section 6.5 D.
    Other(Value),
}

impl Serialize for Payload {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Git(git) => GitPayload { kind: GIT, git }.serialize(serializer),
            Self::Other(value) => value.serialize(serializer),
        }
    }
}

const GIT: &str = "git";

#[derive(Serialize)]
struct GitPayload<'git> {
    kind: &'static str,
    #[serde(flatten)]
    git: &'git Git,
}

/// The kind of the payload of a `command` frame, read with each other member skipped.
#[derive(Deserialize)]
struct KindOfPayload {
    payload: PayloadKind,
}

#[derive(Deserialize)]
struct PayloadKind {
    #[serde(default)]
    kind: Option<String>,
}

#[derive(Deserialize)]
struct GitCommand {
    run: Uuid,
    id: Uuid,
    payload: Git,
}

#[derive(Deserialize)]
struct OtherCommand {
    run: Uuid,
    id: Uuid,
    payload: Value,
}

/// Parses a `command` frame. The kind `git` is parsed straight into a [`Git`], so the token is
/// never held in a `Value`; a payload whose `kind` is not a string is of an other kind.
pub(super) fn command(frame: &[u8]) -> Result<Command, super::Malformed> {
    let git = serde_json::from_slice::<KindOfPayload>(frame)
        .is_ok_and(|read| read.payload.kind.as_deref() == Some(GIT));
    if git {
        let GitCommand { run, id, payload } = super::parse(frame)?;
        return Ok(Command {
            run,
            id,
            payload: Payload::Git(payload),
        });
    }
    let OtherCommand { run, id, payload } = super::parse(frame)?;
    Ok(Command {
        run,
        id,
        payload: Payload::Other(payload),
    })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Stop {
    pub run: Uuid,
    pub reason: StopReason,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ForgetSignIn {
    /// Only the runs of this account end: a different account of the program goes on (THR-342).
    pub account: Uuid,
    pub copy: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Ack {
    pub run: Uuid,
    pub sequence: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshAck {
    pub run: Uuid,
    pub outcome: RefreshOutcome,
    /// The revision of the copy after a `kept` refresh, and only then: the next refresh of the
    /// run names it (K12 Section 8.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<u64>,
}

/// One message from the hub. Its `Debug` shows the type and the run only (LOG-007).
#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum FromHub {
    Hello(Hello),
    Welcome(Welcome),
    Install(Install),
    Start(Box<Start>),
    Command(Command),
    Stop(Stop),
    ForgetSignIn(ForgetSignIn),
    Ack(Ack),
    RefreshAck(RefreshAck),
    Login(Login),
    LoginReply(LoginReply),
    LoginCancel(LoginCancel),
    Ping,
    Pong,
}

impl FromHub {
    /// The run that the message names, if any.
    #[must_use]
    pub fn run(&self) -> Option<Uuid> {
        match self {
            Self::Start(start) => Some(start.run),
            Self::Command(command) => Some(command.run),
            Self::Stop(stop) => Some(stop.run),
            Self::Ack(ack) => Some(ack.run),
            Self::RefreshAck(ack) => Some(ack.run),
            _ => None,
        }
    }
}

/// The serde form of an optional [`Proof`].
mod optional_proof {
    use serde::{Deserialize as _, Deserializer, Serializer};

    use crate::proof::{Proof, base64_bytes};

    #[expect(clippy::ref_option, reason = "the signature that serde's `with` asks")]
    pub fn serialize<S: Serializer>(
        proof: &Option<Proof>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match proof {
            Some(proof) => base64_bytes::serialize(proof, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Proof>, D::Error> {
        #[derive(serde::Deserialize)]
        struct Wrapped(#[serde(with = "base64_bytes")] Proof);
        Ok(Option::<Wrapped>::deserialize(deserializer)?.map(|Wrapped(proof)| proof))
    }
}
