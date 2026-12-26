//! The keys and the pointer buttons that the client holds down, from the `key` and `mouse`
//! instructions that the hub forwards (RA-061, K4 Section 4). Pure and bounded.
//!
//! Before the hub closes its connection to the gateway, for any reason, it sends a release of each:
//! xrdp and x11vnc keep a key down after a connection closes, and x11vnc shows the screen of the
//! person at the computer (the lab of RA-076, `docs/research/gateway-lab.md`). A phone that dropped
//! cannot send the releases itself.

use std::collections::BTreeSet;

use guac_protocol::Instruction;

use super::decimal::decimal;

/// A key symbol of X11 has at most 8 hexadecimal digits, so at most 10 decimal digits.
const KEYSYM_DIGITS: usize = 10;
/// The digits of one coordinate of the pointer, as for `size` (K4 Section 4).
const POINT_DIGITS: usize = 5;
/// The mask of the buttons has one bit for each of the five buttons of Guacamole, so it is at most 31.
const MASK_DIGITS: usize = 2;
/// The most keys that the record holds. A keyboard holds far fewer at one time; a client that
/// sends more cannot make the record grow.
const MOST_KEYS: usize = 64;

/// Where the pointer was last and which of its buttons are down (a mask, 0 for none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pointer {
    x: u32,
    y: u32,
    buttons: u32,
}

#[derive(Debug)]
pub(super) struct Held {
    keys: BTreeSet<u32>,
    pointer: Option<Pointer>,
}

impl Held {
    pub(super) const fn new() -> Self {
        Self {
            keys: BTreeSet::new(),
            pointer: None,
        }
    }

    /// Records a `key` instruction and gives it back for the gateway. `None` for one that the record
    /// cannot hold: a key that goes down there and is not here would stay down after the session.
    pub(super) fn key(&mut self, i: Instruction) -> Option<Instruction> {
        let keysym = decimal(i.args.first()?, KEYSYM_DIGITS)?;
        // guacamole-common-js sends `1` for a press and `0` for a release.
        match i.args.get(1)?.as_str() {
            "0" => {
                self.keys.remove(&keysym);
            }
            "1" if self.keys.len() < MOST_KEYS || self.keys.contains(&keysym) => {
                self.keys.insert(keysym);
            }
            _ => return None,
        }
        Some(i)
    }

    /// Records a `mouse` instruction and gives it back for the gateway, with a place left of the screen
    /// or above it as 0: a drag can end there, and its release must arrive. `None` for one that does
    /// not read.
    pub(super) fn mouse(&mut self, mut i: Instruction) -> Option<Instruction> {
        let x = place(i.args.first()?)?;
        let y = place(i.args.get(1)?)?;
        let buttons = decimal(i.args.get(2)?, MASK_DIGITS)?;
        i.args[0] = x.to_string();
        i.args[1] = y.to_string();
        self.pointer = Some(Pointer { x, y, buttons });
        Some(i)
    }

    /// A release of the buttons that are down, then of each key that is down. The record is empty
    /// after it, so the releases go once.
    pub(super) fn releases(&mut self) -> Vec<Instruction> {
        let buttons = match self.pointer.take() {
            Some(Pointer { x, y, buttons }) if buttons != 0 => Some(Instruction::new(
                "mouse",
                [x.to_string(), y.to_string(), "0".to_owned()],
            )),
            _ => None,
        };
        let keys = std::mem::take(&mut self.keys)
            .into_iter()
            .map(|keysym| Instruction::new("key", [keysym.to_string(), "0".to_owned()]));
        buttons.into_iter().chain(keys).collect()
    }
}

fn place(text: &str) -> Option<u32> {
    match text.strip_prefix('-') {
        Some(outside) => decimal(outside, POINT_DIGITS).map(|_| 0),
        None => decimal(text, POINT_DIGITS),
    }
}
