//! The keys and the pointer buttons that the client holds down, from the `key` and `mouse`
//! instructions that the hub forwards (RA-061, K4 Section 4). Pure and bounded.
//!
//! Before the hub closes its connection to the gateway, for any reason, it sends a release of each:
//! xrdp and x11vnc keep a key down after a connection closes, and x11vnc shows the screen of the
//! person at the computer (the lab of RA-076, `docs/research/gateway-lab.md`). A phone that dropped
//! cannot send the releases itself.

use std::collections::BTreeSet;

use guac_protocol::Instruction;

use super::super::decimal::decimal;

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
pub(in crate::fleet::sessions::tunnel) struct Held {
    keys: BTreeSet<u32>,
    pointer: Option<Pointer>,
}

impl Held {
    pub(in crate::fleet::sessions::tunnel) const fn new() -> Self {
        Self {
            keys: BTreeSet::new(),
            pointer: None,
        }
    }

    /// Records a `key` or a `mouse` instruction that goes to the gateway; each other instruction,
    /// and one whose numbers do not read, changes nothing.
    pub(in crate::fleet::sessions::tunnel) fn see(&mut self, instruction: &Instruction) {
        match (instruction.opcode.as_str(), instruction.args.as_slice()) {
            ("key", [keysym, pressed, ..]) => self.key(keysym, pressed),
            ("mouse", [x, y, buttons, ..]) => self.mouse(x, y, buttons),
            _ => {}
        }
    }

    /// A release of the buttons that are down, then of each key that is down. The record is empty
    /// after it, so the releases go once.
    pub(in crate::fleet::sessions::tunnel) fn releases(&mut self) -> Vec<Instruction> {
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

    /// guacamole-common-js sends `1` for a press and `0` for a release.
    fn key(&mut self, keysym: &str, pressed: &str) {
        let Some(keysym) = decimal(keysym, KEYSYM_DIGITS) else {
            return;
        };
        if pressed == "0" {
            self.keys.remove(&keysym);
        } else if self.keys.len() < MOST_KEYS {
            self.keys.insert(keysym);
        }
    }

    fn mouse(&mut self, x: &str, y: &str, buttons: &str) {
        let read = |text| decimal(text, POINT_DIGITS);
        if let (Some(x), Some(y), Some(buttons)) = (read(x), read(y), decimal(buttons, MASK_DIGITS))
        {
            self.pointer = Some(Pointer { x, y, buttons });
        }
    }
}
