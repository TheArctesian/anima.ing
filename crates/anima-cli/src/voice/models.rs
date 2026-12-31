//! `anima voice models`: the switch of the voice models at this machine.

use std::process::Stdio;

use tokio::process::Command;
use uuid::Uuid;

use crate::daemons::install::program;
use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum ModelsCommand {
    /// Keep models loaded for voice control, also with no hub and on battery (only in a terminal of a person).
    #[command(group(clap::ArgGroup::new("job").required(true).multiple(true)))]
    On {
        /// The copy on this computer that hears speech.
        #[arg(long, value_name = "COPY", group = "job")]
        speech: Option<Uuid>,
        /// The copy on this computer that picks an action.
        #[arg(long, value_name = "COPY", group = "job")]
        choice: Option<Uuid>,
    },
    /// Unload the models and keep them unloaded.
    Off,
    /// Show whether each model is ready, or why it is not.
    Show,
}

impl ModelsCommand {
    fn words(&self, json: bool) -> Vec<String> {
        let mut words = vec!["voice-models".to_owned()];
        match self {
            Self::On { speech, choice } => {
                words.push("on".to_owned());
                for (flag, copy) in [("--speech", speech), ("--choice", choice)] {
                    if let Some(copy) = copy {
                        words.extend([flag.to_owned(), copy.to_string()]);
                    }
                }
            }
            Self::Off => words.push("off".to_owned()),
            Self::Show => {
                words.push("show".to_owned());
                if json {
                    words.push("--json".to_owned());
                }
            }
        }
        words
    }

    /// The daemon program does the work and says the result: it knows the folders and the files.
    ///
    /// # Errors
    /// [`Failure`] when the program is not there, does not start or refuses.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let status = Command::new(program()?)
            .args(self.words(invocation.output.json()))
            .stdin(Stdio::inherit())
            .status()
            .await
            .map_err(|_| failed("The daemon program could not start."))?;
        if status.success() {
            Ok(())
        } else {
            Err(failed("The voice models did not change."))
        }
    }
}

fn failed(message: &str) -> Failure {
    Failure::Usage {
        message: message.to_owned(),
        hint: None,
    }
}
