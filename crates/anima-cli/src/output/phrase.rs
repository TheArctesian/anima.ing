//! A message for a person in parts, each with its tone. Every part is cleaned here (CMD-022).

use super::look::{Look, Tone};
use super::text::clean;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Phrase {
    parts: Vec<(String, Tone)>,
}

impl Phrase {
    #[must_use]
    pub fn plain(self, text: &str) -> Self {
        self.with(text, Tone::Plain)
    }

    /// The name of the thing that the message is about.
    #[must_use]
    pub fn strong(self, text: &str) -> Self {
        self.with(text, Tone::Strong)
    }

    #[must_use]
    pub fn with(mut self, text: &str, tone: Tone) -> Self {
        self.parts.push((text.to_owned(), tone));
        self
    }

    /// Keeps the line breaks.
    #[must_use]
    pub fn lines(&self, look: Look) -> String {
        self.shown(look, |text| {
            let lines: Vec<String> = text
                .split('\n')
                .map(|line| clean(line.strip_suffix('\r').unwrap_or(line)))
                .collect();
            lines.join("\n")
        })
    }

    /// A question on one line; on a terminal what follows the first `?` starts a new line.
    #[must_use]
    pub fn question(&self, look: Look) -> String {
        let mut open = look.styled();
        self.shown(look, |text| {
            let text = clean(text);
            if open && text.contains("? ") {
                open = false;
                text.replacen("? ", "?\n", 1)
            } else {
                text
            }
        })
    }

    fn shown(&self, look: Look, mut cleaned: impl FnMut(&str) -> String) -> String {
        self.parts
            .iter()
            .map(|(text, tone)| look.paint(&cleaned(text), *tone))
            .collect()
    }
}

impl From<&str> for Phrase {
    fn from(text: &str) -> Self {
        Self::default().plain(text)
    }
}

impl From<&String> for Phrase {
    fn from(text: &String) -> Self {
        Self::from(text.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::super::look::Symbols;
    use super::*;

    const COLOUR: Look = Look {
        colour: true,
        symbols: Symbols::Unicode,
        columns: None,
    };

    #[test]
    fn cmd_022_a_name_with_escape_bytes_is_cleaned_in_every_look() {
        let phrase = Phrase::from("Delete ")
            .strong("a\u{1b}[2J\nb")
            .plain("? It goes.");
        assert_eq!(phrase.question(Look::PLAIN), "Delete a [2J b? It goes.");
        assert_eq!(
            phrase.question(COLOUR),
            "Delete \u{1b}[1ma [2J b\u{1b}[0m?\nIt goes."
        );
    }

    #[test]
    fn cmd_020_a_message_keeps_its_line_breaks() {
        let phrase = Phrase::from("one\r\ntwo\t\u{7}\n").plain("three");
        assert_eq!(phrase.lines(Look::PLAIN), "one\ntwo  \nthree");
    }
}
