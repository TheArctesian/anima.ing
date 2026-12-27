//! One answer from a short list, by the arrow keys or its number; pure: no terminal, no I/O (CMD-023).

use super::line::{Ending, Key};
use crate::output::look::{Look, Symbols, Tone};

/// Below this many columns the plain question is asked instead: a line that wraps cannot be redrawn.
pub const LEAST_COLUMNS: usize = 36;

const HINT: &str = "to move, Enter to choose";

pub struct Answer {
    pub label: &'static str,
    pub about: &'static str,
}

/// Every text here is written in this program: nothing from a hub is drawn.
pub struct Choice {
    title: &'static str,
    answers: &'static [Answer],
    at: usize,
}

impl Choice {
    /// The first answer is the default.
    #[must_use]
    pub const fn new(title: &'static str, answers: &'static [Answer]) -> Self {
        Self {
            title,
            answers,
            at: 0,
        }
    }

    #[must_use]
    pub const fn at(&self) -> usize {
        self.at
    }

    pub(super) fn apply(&mut self, key: Key) -> Option<Ending> {
        match key {
            Key::Up | Key::Char('k') => self.at = self.at.saturating_sub(1),
            Key::Down | Key::Char('j') => self.at = (self.at + 1).min(self.answers.len() - 1),
            Key::Char(character) => {
                let number = character.to_digit(10).and_then(|n| usize::try_from(n).ok());
                if let Some(at) = number.and_then(|number| number.checked_sub(1))
                    && at < self.answers.len()
                {
                    self.at = at;
                }
            }
            Key::Enter => return Some(Ending::Answered),
            Key::Interrupt => return Some(Ending::Interrupted),
            Key::End => return Some(Ending::Ended),
            Key::Erase | Key::EraseLine => {}
        }
        None
    }

    /// The whole list; the cursor stays at the end of its last line.
    pub(super) fn drawn(&self, look: Look) -> String {
        let title = look.paint(self.title, Tone::Strong);
        let rows: Vec<String> = (0..self.answers.len())
            .map(|index| self.row(index, look))
            .collect();
        let rows = rows.join("\r\n");
        let keys = if look.symbols == Symbols::Unicode {
            "↑ ↓"
        } else {
            "Up and Down"
        };
        let hint = look.paint(&format!("{keys} {HINT}"), Tone::Muted);
        format!("\r\n{title}\r\n\r\n{rows}\r\n\r\n{hint}")
    }

    /// Draws only the two rows that changed, so that a screen reader does not read the list again.
    pub(super) fn moved(&self, from: usize, look: Look) -> String {
        if from == self.at {
            return String::new();
        }
        [from, self.at]
            .map(|index| {
                let up = self.answers.len() - index + 1;
                let row = self.row(index, look);
                format!("\u{1b}[{up}A\r{row}\u{1b}[K\u{1b}[{up}B\r")
            })
            .concat()
    }

    /// The list becomes one line that says what was chosen.
    pub(super) fn chosen(&self, look: Look) -> String {
        let up = self.answers.len() + 3;
        let title = look.paint(self.title, Tone::Strong);
        let label = self.answers[self.at].label;
        format!("\u{1b}[{up}A\r\u{1b}[J{title}  {label}\r\n\r\n")
    }

    fn row(&self, index: usize, look: Look) -> String {
        let Answer { label, about } = self.answers[index];
        let selected = index == self.at;
        let pointer = match (selected, look.symbols) {
            (false, _) => " ",
            (true, Symbols::Unicode) => "❯",
            (true, _) => ">",
        };
        let tone = if selected {
            Tone::Selected
        } else {
            Tone::Plain
        };
        let line = look.paint(&format!("{pointer} {}  {label}", index + 1), tone);
        if !self.shows_about(look) {
            return line;
        }
        let pad = " ".repeat(self.widest() - label.len() + 3);
        format!("{line}{pad}{}", look.paint(about, Tone::Muted))
    }

    fn widest(&self) -> usize {
        self.answers
            .iter()
            .map(|answer| answer.label.len())
            .max()
            .unwrap_or_default()
    }

    /// One column stays free: some terminals wrap when the last one is filled.
    fn shows_about(&self, look: Look) -> bool {
        let about = self.answers.iter().map(|answer| answer.about.len()).max();
        look.fits(self.widest() + about.unwrap_or_default() + 9)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWERS: &[Answer] = &[
        Answer {
            label: "One",
            about: "the first",
        },
        Answer {
            label: "Second",
            about: "the other",
        },
    ];

    fn look(columns: usize) -> Look {
        Look {
            colour: false,
            symbols: Symbols::Ascii,
            columns: Some(columns),
        }
    }

    fn after(keys: &[Key]) -> usize {
        let mut choice = Choice::new("Pick", ANSWERS);
        for key in keys {
            assert_eq!(choice.apply(*key), None);
        }
        assert_eq!(choice.apply(Key::Enter), Some(Ending::Answered));
        choice.at()
    }

    #[test]
    fn cmd_023_enter_takes_the_default_and_a_number_or_an_arrow_moves() {
        assert_eq!(after(&[]), 0);
        assert_eq!(after(&[Key::Char('2')]), 1);
        assert_eq!(after(&[Key::Char('2'), Key::Char('1')]), 0);
        assert_eq!(after(&[Key::Down]), 1);
        assert_eq!(after(&[Key::Down, Key::Down, Key::Up]), 0);
        assert_eq!(after(&[Key::Up, Key::Char('0'), Key::Char('9')]), 0);
    }

    #[test]
    fn cmd_027_without_colour_the_pointer_shows_the_selected_answer() {
        let drawn = Choice::new("Pick", ANSWERS).drawn(look(80));
        assert!(drawn.contains("\r\n> 1  One      the first\r\n  2  Second   the other\r\n"));
        assert!(!drawn.contains('\u{1b}'), "{drawn:?}");
    }

    #[test]
    fn cmd_023_a_narrow_terminal_shows_only_the_answers() {
        assert!(
            !Choice::new("Pick", ANSWERS)
                .drawn(look(23))
                .contains("the first")
        );
        assert!(
            Choice::new("Pick", ANSWERS)
                .drawn(look(24))
                .contains("the first")
        );
    }
}
