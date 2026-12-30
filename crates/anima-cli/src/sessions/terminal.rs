//! `anima ssh` (K4 Section 8), login token only (INT-003): the hub holds the credential and pins
//! the host key; this program only relays bytes. With a command it runs that one command and
//! exits with its status (RA-091).

pub mod codec;
pub mod console;
pub mod ending;
pub mod link;

use std::io;

use link::{Screen, Streams};

use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::hub::HubError;
use crate::invocation::Invocation;
use crate::raw_mode::RawMode;
use crate::sessions::start::{end, start_ssh};

#[derive(Debug, clap::Args)]
pub struct SshArgs {
    /// The device's ID or its exact name.
    device: String,
    /// Run this one command in place of a terminal, and exit with its status. As with ssh, the
    /// words are joined with spaces and the shell of the device reads them. The hub's audit log
    /// keeps the command.
    #[arg(last = true, value_name = "COMMAND")]
    command: Vec<String>,
}

impl SshArgs {
    /// Runs the terminal session or the command until it ends, then reports how it ended.
    ///
    /// # Errors
    /// [`Failure`] for a refusal, a changed host key, a refused credential, a lost
    /// connection, or a command that ended with a status other than 0.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device_id = resolve(&hub, &self.device).await?;
        let command = (!self.command.is_empty()).then(|| self.command.join(" "));
        let runs_command = command.is_some();
        let interactive = invocation.stdin_terminal() && !runs_command;
        let pixels = console::pixels(console::size());
        let started = start_ssh(&hub, device_id, pixels, command).await?;
        if let Some(note) = &started.wake_note {
            invocation.output.note(note);
        }
        let session = started.session.clone();
        let wait = started.opening_wait();
        let mut socket = match hub.open_tunnel(started.ticket, wait).await {
            Ok(socket) => socket,
            Err(error) => {
                let _ended = end(&hub, &session).await;
                return Err(HubError::from(error).into());
            }
        };
        let raw = if interactive {
            Some(RawMode::enter().map_err(|error| Failure::Input {
                what: "the terminal".to_owned(),
                reason: error.to_string(),
            })?)
        } else {
            None
        };
        let (mut stdout, mut stderr) = (io::stdout(), io::stderr());
        let screen = if runs_command {
            Screen::Command {
                output: &mut stdout,
                errors: &mut stderr,
            }
        } else {
            Screen::Terminal {
                sizes: console::sizes(interactive),
                output: &mut stdout,
            }
        };
        let streams = Streams {
            keys: console::keys(),
            screen,
            stop: console::stop(),
        };
        let ending = link::relay(&mut socket, streams).await;
        drop(raw);
        socket.close().await;
        let recorded = end(&hub, &session).await;
        if runs_command {
            ending::command_verdict(recorded, ending, &self.device)
        } else {
            ending::verdict(recorded, ending, &self.device)
        }
    }
}
