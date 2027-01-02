//! `anima agents sign-in` and `anima agents send-again` (THR-358): the person signs an agent
//! program of this computer in with its own flow. The command shows the page and the code of the
//! vendor; the login stays in the program.

use std::time::Duration;

use agent_threads::control::{
    Action, OneTime, Outcome, SignInPhase, SignInRow, SignInWith, code_ok, key_ok, page_ok,
};
use agent_threads::drive::Program;

use super::drive::{ProgramName, ThreadIdArgs, accepted, one, program_key};
use super::runner::RunnerLink;
use super::threads::shown::program_words;
use crate::failure::{Failure, exit};
use crate::invocation::Invocation;

const LOOK_AGAIN: Duration = Duration::from_millis(500);
/// The status of a command that the person interrupted.
const INTERRUPTED: u8 = 130;

#[derive(Debug, clap::Args)]
pub struct SignInArgs {
    /// `copilot` or `opencode`.
    #[arg(value_enum)]
    program: ProgramName,
    /// What to sign in to OpenCode with.
    #[arg(long, value_enum)]
    with: Option<WithName>,
    /// Sign in also when the program is signed in, for a different account.
    #[arg(long)]
    again: bool,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum WithName {
    /// OpenCode Go and the paid models of OpenCode Zen.
    OpencodeAccount,
    /// The models of your Copilot plan.
    GithubCopilot,
    /// A key of Anthropic; the command asks for it.
    AnthropicKey,
    /// A key of Google Gemini; the command asks for it.
    GeminiKey,
    /// A key of OpenRouter; the command asks for it.
    OpenrouterKey,
}

impl WithName {
    const fn with(self) -> SignInWith {
        match self {
            Self::OpencodeAccount => SignInWith::OpencodeAccount,
            Self::GithubCopilot => SignInWith::GithubCopilot,
            Self::AnthropicKey => SignInWith::AnthropicKey,
            Self::GeminiKey => SignInWith::GeminiKey,
            Self::OpenrouterKey => SignInWith::OpenrouterKey,
        }
    }
}

impl SignInArgs {
    /// # Errors
    /// [`Failure`] for a refusal of the runner, a sign-in that did not complete, or Ctrl-C.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let program = self.program.program();
        let with = chosen(program, self.with)?;
        if !invocation.prompter.interactive() {
            return Err(ended(
                "Run this command in a terminal: the page and the code are for you.",
                exit::USAGE,
            ));
        }
        let key = if with.needs_key() {
            Some(key(invocation)?)
        } else {
            None
        };
        let mut link = RunnerLink::connect().await?;
        let start = Action::SignIn {
            program,
            with,
            again: self.again,
            key,
        };
        let first = row(link.call(start).await?)?;
        let last = tokio::select! {
            last = follow(&mut link, first, invocation) => last?,
            _ = tokio::signal::ctrl_c() => {
                // The link of the loop can hold half an answer.
                let mut link = RunnerLink::connect().await?;
                let now = row(link.call(Action::CancelSignIn).await?)?;
                // The vendor or OpenCode can have it already: then the end says so.
                tokio::select! {
                    last = follow(&mut link, now, invocation) => last?,
                    _ = tokio::signal::ctrl_c() => {
                        return Err(ended("The sign-in goes on without this command.", INTERRUPTED));
                    }
                }
            }
        };
        let words = end_words(&last);
        match last.phase {
            SignInPhase::SignedIn | SignInPhase::AlreadySignedIn => {
                invocation.output.message(&words);
                Ok(())
            }
            SignInPhase::Cancelled => Err(ended(&words, INTERRUPTED)),
            _ => Err(ended(&words, exit::FAILURE)),
        }
    }
}

/// A key never stands on the command line, where other programs can read it.
fn key(invocation: &Invocation) -> Result<OneTime, Failure> {
    let typed = (invocation.prompter).ask_secret("API key", "a terminal")?;
    let key = typed.trim();
    if key_ok(key) {
        return Ok(OneTime::from(key.to_owned()));
    }
    Err(ended("That is not an API key.", exit::USAGE))
}

/// What the person signs in with: `OpenCode` works with several, so the command does not guess.
fn chosen(program: Program, with: Option<WithName>) -> Result<SignInWith, Failure> {
    let with = match (program, with) {
        (_, Some(with)) => with.with(),
        (Program::Copilot, None) => SignInWith::GithubCopilot,
        (Program::Opencode, None) => {
            return Err(ended(
                "Name what to sign in with: --with opencode-account, github-copilot, anthropic-key, gemini-key or openrouter-key.",
                exit::USAGE,
            ));
        }
        (Program::ClaudeCode | Program::Codex | Program::Grok, None) => {
            return Err(ended(
                "This command signs in to copilot and opencode only.",
                exit::USAGE,
            ));
        }
    };
    if with.fits(program) {
        return Ok(with);
    }
    Err(ended(
        "The program has no sign-in of that kind.",
        exit::USAGE,
    ))
}

async fn follow(
    link: &mut RunnerLink,
    mut now: SignInRow,
    invocation: &Invocation,
) -> Result<SignInRow, Failure> {
    let asked = (now.program, now.with);
    let mut shown = false;
    while !now.phase.ended() {
        if let SignInPhase::Waiting { page, code } = &now.phase
            && !shown
        {
            invocation
                .output
                .message(&page_words(asked, page, code.as_ref())?);
            shown = true;
        }
        tokio::time::sleep(LOOK_AGAIN).await;
        now = row(link.call(Action::SignInState).await?)?;
        if (now.program, now.with) != asked {
            return Err(ended("A different sign-in took its place.", exit::FAILURE));
        }
    }
    Ok(now)
}

fn page_words(
    asked: (Program, SignInWith),
    page: &OneTime,
    code: Option<&OneTime>,
) -> Result<String, Failure> {
    if !page_ok(asked, page.shown()) || code.is_some_and(|code| !code_ok(code.shown())) {
        return Err(ended(
            "The sign-in gave a page that is not of its vendor.",
            exit::FAILURE,
        ));
    }
    let code = code.map_or_else(String::new, |code| {
        format!("\nEnter this code there: {}", code.shown())
    });
    Ok(format!(
        "Open this page and approve it:\n{}{code}",
        page.shown()
    ))
}

fn row(outcome: Outcome) -> Result<SignInRow, Failure> {
    match accepted(outcome)? {
        Outcome::SignIn { sign_in: Some(row) } => Ok(row),
        _ => Err(ended("The sign-in is gone. Start it again.", exit::FAILURE)),
    }
}

fn end_words(row: &SignInRow) -> String {
    let name = program_words(program_key(row.program));
    match row.phase {
        SignInPhase::SignedIn if row.with.needs_key() => {
            format!("{name} keeps the key now. Anima has no copy.")
        }
        SignInPhase::SignedIn => format!("Signed in to {name}."),
        SignInPhase::AlreadySignedIn => {
            format!("{name} is signed in on this computer. Use --again for a different account.")
        }
        SignInPhase::NoModels => {
            format!("The sign-in worked, but this account has no models for {name}.")
        }
        SignInPhase::Cancelled => "The sign-in was cancelled.".to_owned(),
        SignInPhase::Expired => "The sign-in ended after 10 minutes. Start it again.".to_owned(),
        SignInPhase::Refused => "The sign-in was not approved.".to_owned(),
        SignInPhase::Failed
        | SignInPhase::Starting
        | SignInPhase::Waiting { .. }
        | SignInPhase::Checking => "The sign-in did not complete. Try again.".to_owned(),
    }
}

/// `anima agents send-again`: the prompt of a thread that stopped with no sign-in, in a new thread.
///
/// # Errors
/// [`Failure`] for a refusal of the runner, or a runner that is not there.
pub async fn send_again(args: ThreadIdArgs, invocation: &Invocation) -> Result<(), Failure> {
    let mut link = RunnerLink::connect().await?;
    let action = Action::SendAgain {
        thread: args.thread,
    };
    if let Outcome::Started { thread, .. } = accepted(link.call(action).await?)? {
        invocation
            .output
            .data(&thread, |thread| one(&thread.to_string()))?;
    }
    Ok(())
}

/// What to run for a thread that stopped because nobody is signed in.
pub(super) fn hint(program: Program, thread: uuid::Uuid) -> Option<String> {
    let name = match program {
        Program::Copilot => "copilot",
        Program::Opencode => "opencode",
        Program::ClaudeCode | Program::Codex | Program::Grok => return None,
    };
    Some(format!(
        "Run `anima agents sign-in {name}`, then `anima agents send-again {thread}`."
    ))
}

fn ended(message: &str, status: u8) -> Failure {
    Failure::Ended {
        message: message.to_owned(),
        status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn th263_opencode_needs_a_choice_and_copilot_has_one_sign_in() {
        assert_eq!(
            chosen(Program::Copilot, None).unwrap(),
            SignInWith::GithubCopilot
        );
        assert!(chosen(Program::Opencode, None).is_err());
        assert!(chosen(Program::Codex, None).is_err());
        assert!(chosen(Program::Copilot, Some(WithName::OpencodeAccount)).is_err());
        assert!(chosen(Program::Opencode, Some(WithName::GithubCopilot)).is_ok());
    }

    #[test]
    fn th263_a_page_that_is_not_of_the_vendor_is_not_shown() {
        let asked = (Program::Opencode, SignInWith::GithubCopilot);
        let code = OneTime::from("WDJB-MJHT".to_owned());
        let page = |text: &str| OneTime::from(text.to_owned());
        let words = page_words(asked, &page("https://github.com/login/device"), Some(&code));
        assert!(words.unwrap().contains("WDJB-MJHT"));
        assert!(
            page_words(
                asked,
                &page("https://example.com/login/device"),
                Some(&code)
            )
            .is_err()
        );
    }
}
