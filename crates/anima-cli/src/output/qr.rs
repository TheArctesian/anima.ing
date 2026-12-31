//! A QR code in the characters of a terminal: two rows of modules in each line.

use std::fmt::Write as _;

use qrcode::{Color, EcLevel, QrCode};

use super::{Output, look::Symbols, write_err};

/// The empty border that a scanner needs, in modules.
const QUIET: usize = 4;
/// Black on white of its own, so that a dark and a light terminal show the same code.
const COLOURS: &str = "\u{1b}[38;5;16;48;5;231m";

impl Output {
    /// Draws `address` as a QR code. False when this terminal cannot show one.
    #[must_use]
    pub fn qr(self, address: &str) -> bool {
        if !self.messages.colour || self.messages.symbols != Symbols::Unicode {
            return false;
        }
        let drawn = Drawn::of(address).filter(|drawn| self.messages.fits(drawn.width));
        if let Some(drawn) = &drawn {
            write_err(&drawn.text);
        }
        drawn.is_some()
    }
}

struct Drawn {
    text: String,
    /// The columns that it takes.
    width: usize,
}

impl Drawn {
    /// `None` when `text` is too long for a QR code.
    fn of(text: &str) -> Option<Self> {
        let code = QrCode::with_error_correction_level(text, EcLevel::L).ok()?;
        let (side, width) = (code.width(), code.width() + 2 * QUIET);
        let dark = |x: usize, y: usize| {
            let inside = (QUIET..QUIET + side).contains(&x) && (QUIET..QUIET + side).contains(&y);
            inside && code[(x - QUIET, y - QUIET)] == Color::Dark
        };
        let mut lines = String::new();
        for y in (0..width).step_by(2) {
            let line: String = (0..width)
                .map(|x| match (dark(x, y), dark(x, y + 1)) {
                    (true, true) => '█',
                    (true, false) => '▀',
                    (false, true) => '▄',
                    (false, false) => ' ',
                })
                .collect();
            let _ = writeln!(lines, "{COLOURS}{line}\u{1b}[0m");
        }
        Some(Self { text: lines, width })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hm_t70_the_code_of_the_approval_page_fits_a_plain_terminal_with_its_border() {
        let drawn = Drawn::of("https://anima.ing/device?code=BCDF-GHJK").unwrap();
        let lines: Vec<String> = (drawn.text.lines())
            .map(|line| line.replace(COLOURS, "").replace("\u{1b}[0m", ""))
            .collect();
        assert!(drawn.width <= 80 && lines.len() <= 20, "{}", lines.len());
        assert!(lines.iter().all(|line| line.chars().count() == drawn.width));
        assert!(lines[..2].iter().all(|line| line.trim().is_empty()));
        // The finder pattern of the top left corner: 7 dark modules, then its hollow row.
        assert!(lines[2].starts_with("    █▀▀▀▀▀█ "), "{}", lines[2]);
        assert!(lines[3].starts_with("    █ ███ █ "), "{}", lines[3]);
    }
}
