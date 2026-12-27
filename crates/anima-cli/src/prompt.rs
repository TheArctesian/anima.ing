//! Without a terminal or with `--no-input`, a question fails and names the flag that gives the answer (CMD-023).

mod choice;
mod hidden;
mod line;

use std::io::{self, BufRead as _, Read as _, Write as _};

use zeroize::Zeroizing;

pub use self::choice::{Answer, Choice};
pub use self::hidden::Hidden;
use crate::failure::Failure;
use crate::output::text::clean;
use crate::output::{Look, Phrase, Tone};

const MAX_ANSWER: usize = 1024;

#[derive(Clone, Copy, Debug)]
pub struct Prompter {
    stdin_terminal: bool,
    no_input: bool,
    yes: bool,
    look: Look,
}

impl Prompter {
    #[must_use]
    pub const fn new(stdin_terminal: bool, no_input: bool, yes: bool) -> Self {
        Self {
            stdin_terminal,
            no_input,
            yes,
            look: Look::PLAIN,
        }
    }

    /// `look` is of standard error, where the questions go.
    #[must_use]
    pub const fn drawing(self, look: Look) -> Self {
        Self { look, ..self }
    }

    /// Whether [`Hidden::choose`] can draw its list here; else [`Prompter::ask`] asks in words.
    #[must_use]
    pub fn draws(self) -> bool {
        self.interactive() && self.look.styled() && self.look.fits(choice::LEAST_COLUMNS)
    }

    /// At a terminal the command would wait without a word, so it says so, or refuses under `--no-input`.
    ///
    /// # Errors
    /// [`Failure::Usage`] when standard input is a terminal and `--no-input` is set.
    pub fn reading_stdin(self, what: &str) -> Result<(), Failure> {
        if !self.stdin_terminal {
            return Ok(());
        }
        if self.no_input {
            return Err(Failure::Usage {
                message: format!(
                    "{what} comes from standard input, which is a terminal and --no-input is set: pipe it in or give a file."
                ),
                hint: None,
            });
        }
        eprintln!("Reading {what} from standard input; end it with Ctrl-D.");
        Ok(())
    }

    #[must_use]
    pub const fn interactive(self) -> bool {
        self.stdin_terminal && !self.no_input
    }

    #[must_use]
    pub const fn asks(self) -> bool {
        !self.yes && self.interactive()
    }

    /// # Errors
    /// [`Failure::Usage`] when it cannot ask; [`Failure::Input`] when the terminal fails.
    pub fn ask(self, what: &str, flag: &str) -> Result<String, Failure> {
        if !self.interactive() {
            return Err(Failure::missing(what, flag));
        }
        answer(&prompt_text(what))
    }

    /// For a secret that follows another question, ask both through one [`Prompter::hide`] (CMD-010).
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask; [`Failure::Cancelled`] for Ctrl-C; [`Failure::Input`] otherwise.
    pub fn ask_secret(self, what: &str, flag: &str) -> Result<Zeroizing<String>, Failure> {
        self.hide(what, flag)?.ask_secret(what)
    }

    /// Keeps echo off across several questions, so nothing typed ahead between them is echoed (CMD-010).
    ///
    /// # Errors
    /// [`Failure::Usage`] when it cannot ask; [`Failure::Input`] when the terminal fails.
    pub fn hide(self, what: &str, flag: &str) -> Result<Hidden, Failure> {
        if !self.interactive() {
            return Err(Failure::missing(what, flag));
        }
        Hidden::start(self.look).map_err(|error| terminal_failure(&error))
    }

    /// The one way every confirmation ends: `--yes`, or `y` at the terminal (CMD-024).
    ///
    /// # Errors
    /// [`Failure::Usage`] naming `--yes` when it cannot ask; [`Failure::Declined`] for any other answer.
    pub fn confirm(self, question: impl Into<Phrase>) -> Result<(), Failure> {
        if self.yes {
            return Ok(());
        }
        if !self.interactive() {
            return Err(Failure::missing("A confirmation", "--yes"));
        }
        let question = question.into().question(self.look);
        let choices = self.look.paint("[y/N]", Tone::Warning);
        decision(&answer(&format!("{question} {choices}: "))?)
    }
}

/// Shows `prompt` and reads one line.
fn answer(prompt: &str) -> Result<String, Failure> {
    eprint!("{prompt}");
    io::stderr()
        .flush()
        .map_err(|error| terminal_failure(&error))?;
    let mut line = String::new();
    io::stdin()
        .lock()
        .take(MAX_ANSWER as u64)
        .read_line(&mut line)
        .map_err(|error| terminal_failure(&error))?;
    Ok(line.trim().to_owned())
}

/// Callers build `what` from names the hub gave, so it is cleaned here (S1).
fn prompt_text(what: &str) -> String {
    format!("{}: ", clean(what))
}

fn decision(answer: &str) -> Result<(), Failure> {
    if matches!(answer.to_ascii_lowercase().as_str(), "y" | "yes") {
        Ok(())
    } else {
        Err(Failure::Declined)
    }
}

fn terminal_failure(error: &io::Error) -> Failure {
    Failure::Input {
        what: "the terminal".to_owned(),
        reason: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_024_only_y_or_yes_in_any_case_confirms() {
        for yes in ["y", "Y", "yes", "YES", "Yes"] {
            assert!(decision(yes).is_ok(), "{yes}");
        }
        for no in ["", "n", "no", "yep", "ok", "yes please", "1"] {
            assert!(matches!(decision(no), Err(Failure::Declined)), "{no}");
        }
    }

    #[test]
    fn cmd_024_s1_a_question_with_escape_bytes_is_shown_clean() {
        let shown = prompt_text("Delete maintenance window \u{1b}[2Jgood\u{202E}?");
        assert_eq!(shown, "Delete maintenance window  [2Jgood?: ");
    }

    #[test]
    fn cmd_025_standard_input_at_a_terminal_is_announced_or_refused_under_no_input() {
        assert!(Prompter::new(false, true, false).reading_stdin("x").is_ok());
        assert!(Prompter::new(true, false, false).reading_stdin("x").is_ok());
        let refused = Prompter::new(true, true, false).reading_stdin("The document");
        assert!(matches!(refused, Err(Failure::Usage { .. })));
    }

    #[test]
    fn cmd_024_only_a_terminal_without_yes_or_no_input_asks_a_person() {
        assert!(Prompter::new(true, false, false).asks());
        for (terminal, no_input, yes) in [
            (true, false, true),
            (true, true, false),
            (false, false, false),
        ] {
            assert!(
                !Prompter::new(terminal, no_input, yes).asks(),
                "{terminal} {no_input} {yes}"
            );
        }
    }

    #[test]
    fn cmd_024_yes_confirms_and_no_terminal_without_yes_is_a_usage_failure() {
        assert!(Prompter::new(false, false, true).confirm("Delete?").is_ok());
        let refused = Prompter::new(false, false, false).confirm("Delete?");
        assert!(matches!(refused, Err(Failure::Usage { .. })));
    }
}
