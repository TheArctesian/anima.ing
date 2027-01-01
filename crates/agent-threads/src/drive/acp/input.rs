//! The lines that go to an ACP program, and the IDs of its requests.

use crate::drive::{Attached, DriveError, Effort, Mode, Prompt};
use serde_json::{Value, json};

use super::AcpAgent;

/// A request of the start of a session, in the order that they go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setup {
    Initialize,
    Session,
    Model,
    Effort,
}

impl Setup {
    const ALL: [Self; 4] = [Self::Initialize, Self::Session, Self::Model, Self::Effort];

    const fn word(self) -> &'static str {
        match self {
            Self::Initialize => "initialize",
            Self::Session => "session",
            Self::Model => "model",
            Self::Effort => "effort",
        }
    }
}

/// A setting of a session that `session/set_config_option` changes, with its new value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting<'a> {
    Model(&'a str),
    Effort(Effort),
}

impl AcpAgent {
    /// The ID of a request of the start.
    #[must_use]
    pub fn setup_id(&self, setup: Setup) -> String {
        format!("{}-{}", self.key, setup.word())
    }

    /// The request of the start that `id` names.
    #[must_use]
    pub fn setup(&self, id: &str) -> Option<Setup> {
        Setup::ALL
            .into_iter()
            .find(|setup| self.setup_id(*setup) == id)
    }

    /// The ID of the prompt of the turn `number` of a thread.
    #[must_use]
    pub fn turn_id(&self, number: u64) -> String {
        format!("{}-turn-{number}", self.key)
    }

    /// The ID of the change `number` of the settings of a running thread.
    #[must_use]
    pub fn change_id(&self, number: u64) -> String {
        format!("{}-change-{number}", self.key)
    }

    #[must_use]
    pub fn initialize(&self) -> String {
        super::call(
            &self.setup_id(Setup::Initialize),
            "initialize",
            &json!({
                "protocolVersion":1, "clientCapabilities":{},
                "clientInfo":{"name":"anima", "version":env!("CARGO_PKG_VERSION")}
            }),
        )
    }

    /// # Errors
    /// [`DriveError::Refused`] for a mode that the program cannot hold.
    pub fn new_session(&self, folder: &str, mode: Mode) -> Result<String, DriveError> {
        let meta = (self.mode)(mode).ok_or(DriveError::Refused {
            what: "permission mode",
        })?;
        Ok(super::call(
            &self.setup_id(Setup::Session),
            "session/new",
            &json!({"cwd":folder, "mcpServers":[], "_meta":meta}),
        ))
    }

    #[must_use]
    pub fn configure(&self, id: &str, session: &str, setting: Setting<'_>) -> String {
        let (key, value) = match setting {
            Setting::Model(model) => (self.model_option, model),
            Setting::Effort(effort) => (self.effort_option, effort.as_str()),
        };
        super::call(
            id,
            "session/set_config_option",
            &json!({
                "sessionId":session,"configId":key,"value":value
            }),
        )
    }

    #[must_use]
    pub fn prompt(&self, turn: u64, session: &str, prompt: &Prompt) -> String {
        super::call(
            &self.turn_id(turn),
            "session/prompt",
            &json!({"sessionId":session,"prompt":blocks(prompt)}),
        )
    }

    /// Stops the running turn; ACP answers it with the end of the prompt.
    #[must_use]
    pub fn cancel(&self, session: &str) -> String {
        json!({"jsonrpc":"2.0", "method":"session/cancel", "params":{"sessionId":session}})
            .to_string()
    }
}

fn blocks(prompt: &Prompt) -> Vec<Value> {
    let mut blocks: Vec<Value> =
        vec![json!({"type":"text", "text":prompt.words(|file| file.kind.inline().is_none())})];
    for file in &prompt.attachments {
        if let Attached::Image {
            kind,
            inline: Some(bytes),
        } = &file.kind
        {
            blocks.push(json!({"type":"image", "mimeType":kind.mime(), "data":bytes}));
        } else if file.kind.inline().is_some() {
            blocks.push(json!({"type":"text", "text":format!("Read the attached file at {}",file.path.display())}));
        }
    }
    blocks
}
