//! How a stream may be drawn on. A pipe is always [`Look::PLAIN`], so its bytes never change (CMD-020, CMD-027).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Symbols {
    /// A pipe or a `dumb` terminal: no symbol, no layout for a person.
    #[default]
    None,
    Ascii,
    Unicode,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub colour: bool,
    pub symbols: Symbols,
    /// The width of the terminal, when it is known.
    pub columns: Option<usize>,
}

/// Only the 16 colours of the terminal, so that its own light or dark scheme applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Good,
    Bad,
    Warning,
    Muted,
    Strong,
    Accent,
    /// The selected line of a choice and a code to read out.
    Selected,
    /// The word `error:`.
    Failure,
    Link,
}

impl Look {
    pub const PLAIN: Self = Self {
        colour: false,
        symbols: Symbols::None,
        columns: None,
    };

    #[must_use]
    pub fn styled(self) -> bool {
        self.symbols != Symbols::None
    }

    #[must_use]
    pub fn fits(self, width: usize) -> bool {
        self.columns.is_none_or(|columns| width <= columns)
    }

    #[must_use]
    pub fn paint(self, text: &str, tone: Tone) -> String {
        let code = match tone {
            Tone::Plain => return text.to_owned(),
            Tone::Good => "32",
            Tone::Bad => "31",
            Tone::Warning => "33",
            Tone::Muted => "2",
            Tone::Strong => "1",
            Tone::Accent => "36",
            Tone::Selected => "1;36",
            Tone::Failure => "1;31",
            Tone::Link => "4;36",
        };
        if self.colour && !text.is_empty() {
            format!("\u{1b}[{code}m{text}\u{1b}[0m")
        } else {
            text.to_owned()
        }
    }
}

impl Symbols {
    /// `locale` is the first of `LC_ALL`, `LC_CTYPE` and `LANG` that is set.
    #[must_use]
    pub fn of(term: Option<&str>, locale: Option<&str>) -> Self {
        let dumb = match term {
            Some(term) => term == "dumb",
            // Windows consoles set no TERM; a Unix terminal always does.
            None => !cfg!(windows),
        };
        let unicode = locale.map_or(cfg!(any(windows, target_os = "macos")), |locale| {
            let locale = locale.to_ascii_lowercase();
            locale.contains("utf-8") || locale.contains("utf8")
        });
        match (dumb, unicode) {
            (true, _) => Self::None,
            (false, true) => Self::Unicode,
            (false, false) => Self::Ascii,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_027_a_dumb_terminal_is_plain_and_the_locale_chooses_the_symbols() {
        let xterm = Some("xterm-256color");
        assert_eq!(
            Symbols::of(Some("dumb"), Some("en_US.UTF-8")),
            Symbols::None
        );
        assert_eq!(Symbols::of(xterm, Some("en_US.UTF-8")), Symbols::Unicode);
        assert_eq!(Symbols::of(xterm, Some("de_DE.utf8")), Symbols::Unicode);
        assert_eq!(Symbols::of(xterm, Some("C")), Symbols::Ascii);
        #[cfg(unix)]
        assert_eq!(Symbols::of(None, Some("en_US.UTF-8")), Symbols::None);
    }
}
