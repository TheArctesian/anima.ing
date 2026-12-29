//! Data on standard output, messages and errors on standard error (CMD-020, CMD-022).

pub mod look;
pub mod phrase;
mod qr;
pub mod stream;
pub mod table;
pub mod text;

use std::fmt::Write as _;
use std::io::{self, Write as _};

use serde::Serialize;

use crate::failure::{Failure, Hint};
use crate::hub::FieldError;
pub use look::{Look, Tone};
pub use phrase::Phrase;
pub use table::{Cell, Table};

#[derive(Clone, Copy, Debug)]
pub struct Output {
    json: bool,
    look: Look,
    messages: Look,
    /// Standard output is a terminal: JSON goes out with its control characters escaped, still the same value.
    terminal: bool,
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: ErrorFields<'a>,
}

#[derive(Serialize)]
struct ErrorFields<'a> {
    code: &'a str,
    message: &'a str,
    hint: Option<&'a str>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    fields: &'a [FieldError],
}

struct Shown {
    code: &'static str,
    message: String,
    hint: Option<Hint>,
    fields: Vec<FieldError>,
}

impl Shown {
    fn of(failure: &Failure) -> Self {
        let hint = failure.hint().map(|hint| match hint {
            Hint::Run(command) => Hint::Run(text::clean(&command)),
            Hint::Say(sentence) => Hint::Say(text::clean(&sentence)),
        });
        Self {
            code: failure.code(),
            message: text::clean(&failure.to_string()),
            hint,
            fields: failure
                .fields()
                .iter()
                .map(|field| FieldError {
                    field: text::clean(&field.field),
                    message: text::clean(&field.message),
                })
                .collect(),
        }
    }

    /// The CMD-022 JSON object on one line.
    fn json(&self) -> String {
        let body = ErrorBody {
            error: ErrorFields {
                code: self.code,
                message: &self.message,
                hint: self.hint.as_ref().map(Hint::text),
                fields: &self.fields,
            },
        };
        // Strings and string pairs cannot fail to serialise, and there is nowhere else to report it.
        serde_json::to_string(&body).unwrap_or_default()
    }

    fn lines(&self, look: Look) -> String {
        let mut lines = format!("{} {}\n", look.paint("error:", Tone::Failure), self.message);
        for field in &self.fields {
            let _ = writeln!(lines, "  {}: {}", field.field, field.message);
        }
        match &self.hint {
            Some(Hint::Run(command)) if look.colour => {
                let (hint, command) = (
                    look.paint("hint:", Tone::Accent),
                    look.paint(command, Tone::Accent),
                );
                let _ = writeln!(lines, "{hint}  run {command}");
            }
            Some(Hint::Run(command)) => {
                let _ = writeln!(lines, "hint: run `{command}`");
            }
            Some(Hint::Say(sentence)) if look.colour => {
                let _ = writeln!(lines, "{}  {sentence}", look.paint("hint:", Tone::Accent));
            }
            Some(Hint::Say(sentence)) => {
                let _ = writeln!(lines, "hint: {sentence}");
            }
            None => {}
        }
        lines
    }
}

impl Output {
    /// `look` is of standard output and `messages` of standard error.
    #[must_use]
    pub const fn new(json: bool, stdout_terminal: bool, look: Look, messages: Look) -> Self {
        Self {
            json,
            look,
            messages,
            terminal: stdout_terminal,
        }
    }

    #[must_use]
    pub const fn json(self) -> bool {
        self.json
    }

    /// # Errors
    /// [`Failure::Write`] when standard output fails, other than a closed pipe.
    pub fn data<T: Serialize>(
        self,
        value: &T,
        table: impl FnOnce(&T) -> Table,
    ) -> Result<(), Failure> {
        if self.json {
            write_out(&self.json_text(value)?)
        } else {
            write_out(&table(value).render(self.look))
        }
    }

    fn json_text<T: Serialize>(self, value: &T) -> Result<String, Failure> {
        let text = serde_json::to_string_pretty(value).map_err(|error| Failure::Write {
            reason: error.to_string(),
        })?;
        Ok(self.for_stdout(&format!("{text}\n")))
    }

    fn for_stdout(self, json: &str) -> String {
        if self.terminal {
            text::json_for_terminal(json)
        } else {
            json.to_owned()
        }
    }

    /// # Errors
    /// As [`Output::data`].
    pub fn line(self, text: &str) -> Result<(), Failure> {
        write_out(&format!("{text}\n"))
    }

    /// Prints the text of a file exactly, with no line break added.
    ///
    /// # Errors
    /// As [`Output::data`].
    pub fn file(self, file: &str) -> Result<(), Failure> {
        if self.terminal {
            write_out(&text::clean_file(file))
        } else {
            write_out(file)
        }
    }

    /// # Errors
    /// As [`Output::data`].
    pub fn raw(self, value: &serde_json::Value) -> Result<(), Failure> {
        write_out(&self.for_stdout(&format!("{value:#}\n")))
    }

    pub fn note(self, message: impl Into<Phrase>) {
        if !self.json {
            self.message(message);
        }
    }

    /// A note that the command did what was asked.
    pub fn done(self, message: impl Into<Phrase>) {
        if self.json {
            return;
        }
        if self.messages.symbols == look::Symbols::Unicode {
            write_err(&format!("{} ", self.messages.paint("✓", Tone::Good)));
        }
        self.message(message);
    }

    /// Only a person at a terminal reads that the command waits.
    pub fn waiting(self, what: &str) {
        if self.messages.styled() {
            self.note(Phrase::default().with(what, Tone::Muted));
        }
    }

    /// An empty line between two steps, at a terminal only.
    pub fn gap(self) {
        if self.messages.styled() {
            write_err("\n");
        }
    }

    /// Shown also with `--json`: the person must see what a question is about before answering (CMD-024).
    pub fn message(self, message: impl Into<Phrase>) {
        let shown = message.into().lines(self.messages);
        write_err(&format!("{}\n", shown.strip_suffix('\n').unwrap_or(&shown)));
    }

    /// Draws `address` as a QR code. False when this terminal cannot show one.
    #[must_use]
    pub fn qr(self, address: &str) -> bool {
        if !self.messages.colour || self.messages.symbols != look::Symbols::Unicode {
            return false;
        }
        let drawn = qr::Drawn::of(address).filter(|drawn| self.messages.fits(drawn.width));
        if let Some(drawn) = &drawn {
            write_err(&drawn.text);
        }
        drawn.is_some()
    }

    /// Every string is cleaned here, so no command has to (S2).
    pub fn failure(self, failure: &Failure) {
        let shown = Shown::of(failure);
        if self.json {
            write_err(&format!("{}\n", shown.json()));
        } else {
            write_err(&shown.lines(self.messages));
        }
    }
}

fn write_out(text: &str) -> Result<(), Failure> {
    let mut stdout = io::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(Failure::Write {
            reason: error.to_string(),
        }),
        _ => Ok(()),
    }
}

/// A failure here has no other place to be reported.
fn write_err(text: &str) {
    let _ = io::stderr().lock().write_all(text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(message: &str, hint: Hint) -> Failure {
        Failure::Usage {
            message: message.to_owned(),
            hint: Some(hint),
        }
    }

    #[test]
    fn cmd_022_s2_a_hint_with_escape_bytes_is_cleaned_in_text_and_json() {
        let hostile = usage(
            "Two devices.\u{1b}[2J",
            Hint::run("anima device get a\u{1b}]0;pwned\u{7}b\u{202E}"),
        );
        let shown = Shown::of(&hostile);
        for text in [shown.lines(Look::PLAIN), shown.json()] {
            assert!(!text.contains(['\u{1b}', '\u{7}', '\u{202E}']), "{text:?}");
        }
        assert!(
            shown
                .lines(Look::PLAIN)
                .contains("hint: run `anima device get a ]0;pwned b`")
        );
    }

    #[test]
    fn cmd_022_c6_a_sentence_hint_is_not_printed_as_a_command() {
        let shown = Shown::of(&usage(
            "Not that.",
            Hint::say("Pass --yes to skip the question."),
        ));
        assert!(
            shown
                .lines(Look::PLAIN)
                .ends_with("hint: Pass --yes to skip the question.\n")
        );
        assert!(!shown.lines(Look::PLAIN).contains("run `"));
        assert!(
            shown
                .json()
                .contains(r#""hint":"Pass --yes to skip the question.""#)
        );
    }

    #[test]
    fn cmd_022_a_coloured_error_keeps_its_words_and_loses_only_the_quotes() {
        let shown = Shown::of(&usage("Not that.", Hint::run("anima device list")));
        let look = Look {
            colour: true,
            symbols: look::Symbols::Unicode,
            columns: None,
        };
        assert_eq!(
            shown.lines(look),
            "\u{1b}[1;31merror:\u{1b}[0m Not that.\n\u{1b}[36mhint:\u{1b}[0m  run \u{1b}[36manima device list\u{1b}[0m\n"
        );
        let no_colour = Look {
            colour: false,
            ..look
        };
        assert_eq!(shown.lines(no_colour), shown.lines(Look::PLAIN));
    }

    #[test]
    fn cmd_022_json_to_a_terminal_escapes_del_c1_and_bidi_and_keeps_the_value() {
        let hostile = serde_json::json!({
            "description": "a\u{7f}b\u{9b}31mc\u{202e}d\u{2066}e\u{e0041}f",
            "plain": "Ünïcode ✓",
        });
        let terminal = Output::new(true, true, Look::PLAIN, Look::PLAIN)
            .json_text(&hostile)
            .unwrap();
        assert!(
            !terminal.contains(['\u{7f}', '\u{9b}', '\u{202e}', '\u{2066}', '\u{e0041}']),
            "{terminal:?}"
        );
        let escaped = "a#u007fb#u009b31mc#u202ed#u2066e#udb40#udc41f".replace('#', "\\");
        assert!(terminal.contains(&escaped), "{terminal}");
        assert!(terminal.contains("Ünïcode ✓"), "ordinary text stays");
        let read: serde_json::Value = serde_json::from_str(&terminal).unwrap();
        assert_eq!(read, hostile, "the same value");

        let piped = Output::new(true, false, Look::PLAIN, Look::PLAIN)
            .json_text(&hostile)
            .unwrap();
        assert_eq!(
            piped,
            serde_json::to_string_pretty(&hostile).unwrap() + "\n"
        );
    }

    #[test]
    fn cmd_021_c5_a_declined_confirmation_is_exit_1_with_the_declined_code() {
        assert_eq!(Failure::Declined.exit_code(), 1);
        let shown = Shown::of(&Failure::Declined);
        assert!(
            shown.json().contains(r#""code":"DECLINED""#),
            "{}",
            shown.json()
        );
    }
}
