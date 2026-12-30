//! Cells are cleaned of control characters, and colour goes on after the padding, so escape codes
//! never shift a column (CMD-020, CMD-027).

mod layout;

use super::look::{Look, Symbols, Tone};
use super::text::clean;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    text: String,
    tone: Tone,
    status: bool,
}

#[derive(Debug, Default)]
pub struct Table {
    header: Vec<&'static str>,
    rows: Vec<Vec<Cell>>,
}

impl Cell {
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self::toned(text, Tone::Plain)
    }

    #[must_use]
    pub fn toned(text: &str, tone: Tone) -> Self {
        Self {
            text: clean(text),
            tone,
            status: false,
        }
    }

    #[must_use]
    pub fn status(name: &str) -> Self {
        let tone = match name {
            "UP" => Tone::Good,
            "DOWN" => Tone::Bad,
            "DEGRADED" => Tone::Warning,
            _ => Tone::Muted,
        };
        Self {
            status: true,
            ..Self::toned(name, tone)
        }
    }

    /// A status has a symbol and its word, so that colour never carries it alone (TUI-032).
    fn shown(&self, symbols: Symbols) -> String {
        let marks = match (self.status, self.text.as_str()) {
            (true, "UP") => ('▲', '+'),
            (true, "DOWN") => ('▼', '!'),
            (true, "DEGRADED") => ('◆', '~'),
            (true, "MAINTENANCE") => ('■', 'm'),
            (true, "UNKNOWN") => ('?', '?'),
            _ => return self.text.clone(),
        };
        match symbols {
            Symbols::None => self.text.clone(),
            Symbols::Ascii => format!("{} {}", marks.1, self.text),
            Symbols::Unicode => format!("{} {}", marks.0, self.text),
        }
    }
}

impl From<&str> for Cell {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<String> for Cell {
    fn from(text: String) -> Self {
        Self::new(&text)
    }
}

impl Table {
    #[must_use]
    pub fn new(header: Vec<&'static str>) -> Self {
        Self {
            header,
            rows: Vec::new(),
        }
    }

    #[must_use]
    pub fn record() -> Self {
        Self::default()
    }

    pub fn row(&mut self, cells: Vec<Cell>) {
        self.rows.push(cells);
    }

    pub fn pair(&mut self, label: &str, value: impl Into<Cell>) {
        self.rows
            .push(vec![Cell::toned(label, Tone::Muted), value.into()]);
    }

    #[must_use]
    pub fn render(&self, look: Look) -> String {
        layout::render(&self.header, &self.rows, look)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLOUR: Look = Look {
        colour: true,
        symbols: Symbols::Unicode,
        columns: None,
    };

    fn sample() -> Table {
        let mut table = Table::new(vec!["NAME", "STATUS"]);
        table.row(vec!["nas".into(), Cell::status("DOWN")]);
        table.row(vec!["laptop-é".into(), Cell::status("UP")]);
        table
    }

    fn devices(columns: usize) -> String {
        let mut table = Table::new(vec!["NAME", "STATUS", "ID"]);
        table.row(vec![
            "nas".into(),
            Cell::status("UP"),
            "0190a000-0000".into(),
        ]);
        table.render(Look {
            colour: false,
            symbols: Symbols::Ascii,
            columns: Some(columns),
        })
    }

    #[test]
    fn cmd_020_a_pipe_gets_the_words_alone_in_columns() {
        assert_eq!(
            sample().render(Look::PLAIN),
            "NAME      STATUS\nnas       DOWN\nlaptop-é  UP\n"
        );
    }

    #[test]
    fn cmd_027_colour_does_not_shift_the_columns() {
        let painted = sample().render(COLOUR);
        assert!(
            painted.contains("\u{1b}[1mnas\u{1b}[0m       \u{1b}[31m▼ DOWN\u{1b}[0m\n"),
            "{painted:?}"
        );
    }

    #[test]
    fn cmd_020_a_narrow_terminal_keeps_every_value_whole() {
        assert_eq!(
            devices(27),
            "NAME  STATUS  ID\nnas   + UP    0190a000-0000\n"
        );
        assert_eq!(
            devices(26),
            "NAME  STATUS\nnas   + UP\n  ID  0190a000-0000\n"
        );
        assert_eq!(
            devices(12),
            "NAME    nas\nSTATUS  + UP\nID      0190a000-0000\n"
        );
    }

    #[test]
    fn cmd_020_a_long_last_column_wraps_under_itself() {
        let mut table = Table::new(vec!["AT", "MESSAGE"]);
        table.row(vec![
            "09:00".into(),
            "the disk of nas is nearly full".into(),
        ]);
        let look = Look {
            columns: Some(24),
            ..COLOUR
        };
        let narrow = table.render(Look {
            colour: false,
            ..look
        });
        assert_eq!(
            narrow,
            "AT     MESSAGE\n09:00  the disk of nas\n       is nearly full\n"
        );
    }

    #[test]
    fn cmd_020_a_record_is_labels_and_values() {
        let mut table = Table::record();
        table.pair("Name", "nas");
        table.pair("Host", "10.0.0.2\u{1b}[2J");
        assert_eq!(table.render(Look::PLAIN), "Name  nas\nHost  10.0.0.2 [2J\n");
    }
}
