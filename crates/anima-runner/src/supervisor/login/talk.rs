//! The talk with the program of a vendor during a sign-in (K12 Section 8.4): its fixed arguments,
//! the page and the one-time code from its output, and the one code of the person into its input.
//! Only a page that `agent_threads` knows leaves this module; no other output is kept or logged.

use std::{process::Stdio, time::Duration};

use agent_threads::managed::provider_login::challenge::{self, LARGEST_OUTPUT};
use anima_runner_channel::{
    message::{
        Program,
        login::{Challenge, LoginState, ShownCode},
    },
    secret::LoginCode,
};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    process::Child,
    sync::mpsc,
    time::timeout,
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::Logins;
use crate::{install::Plan, supervisor::life::vendor::program_of};

/// The longest write of a code into the program.
const WRITE_LIMIT: Duration = Duration::from_secs(5);

/// The page, and the code to enter there, once the output of `program` holds them whole.
fn found(program: Program, output: &[u8]) -> Option<Challenge> {
    match program {
        Program::Codex => {
            let code = LoginCode::new(challenge::codex(output)?)?;
            Some(Challenge {
                url: challenge::CODEX_PAGE.to_owned(),
                code: Some(ShownCode(code)),
            })
        }
        Program::ClaudeCode => Some(Challenge {
            url: challenge::claude(output)?.to_string(),
            code: None,
        }),
    }
}

impl Logins {
    fn start(&self, plan: &Plan, home: &str) -> Option<Child> {
        let arguments = challenge::arguments(program_of(plan.recipe.program))?;
        let home = self.runs_folder.join(home);
        let mut command = self.installer.children.command(&plan.binary, self.user);
        command
            .args(arguments)
            .env("HOME", &home)
            .env("LANG", "C.UTF-8")
            .envs(plan.recipe.environment.iter().copied())
            .current_dir(&home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        command.spawn().ok()
    }

    /// Runs the sign-in of the program until it ends; `Some` when it says that it signed in: it
    /// showed its page, got the code of the person when it asks for one, and ended with 0.
    pub(super) async fn talk(
        &self,
        (login, plan): (Uuid, &Plan),
        home: &str,
        mut replies: mpsc::Receiver<LoginCode>,
    ) -> Option<()> {
        let program = plan.recipe.program;
        let mut child = self.start(plan, home)?;
        let (mut input, mut output) = (child.stdin.take(), child.stdout.take()?);
        let asks = program == Program::ClaudeCode;
        if !asks {
            input = None;
        }
        // Room for the whole output, so the buffer never grows into a copy that is not wiped.
        let mut heard = Zeroizing::new(Vec::with_capacity(LARGEST_OUTPUT));
        let mut chunk = Zeroizing::new([0_u8; 1024]);
        let (mut open, mut shown) = (true, false);
        loop {
            tokio::select! {
                read = output.read(chunk.as_mut()), if open => {
                    let read = read.ok()?;
                    open = read > 0;
                    if heard.len() + read > LARGEST_OUTPUT {
                        return None;
                    }
                    heard.extend_from_slice(&chunk[..read]);
                    if !shown && let Some(challenge) = found(program, &heard) {
                        shown = true;
                        self.challenge(login, challenge).await;
                    }
                }
                Some(code) = replies.recv(), if shown && input.is_some() => {
                    let mut line = Zeroizing::new(Vec::with_capacity(code.expose().len() + 1));
                    line.extend_from_slice(code.expose().as_bytes());
                    line.push(b'\n');
                    let mut input = input.take()?;
                    timeout(WRITE_LIMIT, input.write_all(&line)).await.ok()?.ok()?;
                    self.step(login, LoginState::Checking).await;
                }
                status = child.wait() => {
                    let ended = status.ok()?.success() && shown && input.is_none();
                    return ended.then_some(());
                }
            }
        }
    }
}
