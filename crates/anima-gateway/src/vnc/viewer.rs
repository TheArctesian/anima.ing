//! What a viewer on the operator's own device may send to a Mac when the gateway passes the VNC
//! stream through (RA-084). The viewer is not trusted: each message is one the gateway knows, or the
//! session ends. Message layouts are those of rootshell-vnc (MIT, Rootshell LLC).

const POINTER_BYTES: usize = 6;
const KEY_BYTES: usize = 8;
/// The most bytes that are read before a message's length is known: Apple's clipboard header.
const LONGEST_HEADER: usize = 16;
const MOST_ENCODINGS: usize = 64;
/// Apple's own viewer sends no larger clipboard.
const LARGEST_CLIPBOARD: usize = 7 * 1024 * 1024;
/// Scrolls and gestures are at most 58 bytes; the viewer's own description is 66.
const LARGEST_APPLE_BODY: usize = 256;
/// As the hub keeps for a Guacamole session (RA-061).
const MOST_KEYS_DOWN: usize = 64;

/// What the device's policy and the kind of session let the viewer do.
#[derive(Clone, Copy, Debug)]
pub struct Permitted {
    /// Off for a view-only session.
    pub input: bool,
    /// The viewer's clipboard may go to the device (RA-033).
    pub paste: bool,
}

/// The viewer sent what it may not. The session ends; nothing of the message is kept (LOG-007).
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NotAllowed {
    #[error("a message type a viewer may not send")]
    MessageType,
    #[error("a message longer than its limit")]
    TooLong,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Which picture to send, and how.
    Picture,
    Input,
    Clipboard,
}

struct Message {
    kind: Kind,
    length: usize,
}

/// The viewer's side of a passed-through session.
#[derive(Debug)]
pub struct Viewer {
    permitted: Permitted,
    /// The start of a message whose length is not known yet, or a whole key or pointer message.
    unread: Vec<u8>,
    /// Bytes of the present message still to come.
    left: usize,
    passes: bool,
    keys: Vec<[u8; 4]>,
    pointer: [u8; POINTER_BYTES],
}

impl Viewer {
    #[must_use]
    pub const fn new(permitted: Permitted) -> Self {
        Self {
            permitted,
            unread: Vec::new(),
            left: 0,
            passes: false,
            keys: Vec::new(),
            pointer: [5, 0, 0, 0, 0, 0],
        }
    }

    /// Takes bytes as they arrive from the viewer; returns those that may go to the device.
    ///
    /// # Errors
    /// [`NotAllowed`]: the session ends.
    pub fn receive(&mut self, mut bytes: &[u8]) -> Result<Vec<u8>, NotAllowed> {
        let mut to_device = Vec::with_capacity(bytes.len());
        while !bytes.is_empty() {
            if self.left > 0 {
                let (here, rest) = bytes.split_at(self.left.min(bytes.len()));
                if self.passes {
                    to_device.extend_from_slice(here);
                }
                self.left -= here.len();
                bytes = rest;
                continue;
            }
            self.unread.push(bytes[0]);
            bytes = &bytes[1..];
            let Some(message) = message(&self.unread)? else {
                debug_assert!(self.unread.len() < LONGEST_HEADER, "a header has a length");
                continue;
            };
            self.passes = match message.kind {
                Kind::Picture => true,
                Kind::Input => self.permitted.input,
                Kind::Clipboard => self.permitted.paste,
            };
            self.left = message.length - self.unread.len();
            self.passes = self.passes && self.notes_held();
            if self.passes {
                to_device.extend_from_slice(&self.unread);
            }
            self.unread.clear();
        }
        Ok(to_device)
    }

    /// Lets go of each button and key that is down, so none stays held on the device when the
    /// session ends (RA-061).
    #[must_use]
    pub fn release(&mut self) -> Vec<u8> {
        let mut to_device = Vec::new();
        if self.pointer[1] != 0 {
            self.pointer[1] = 0;
            to_device.extend_from_slice(&self.pointer);
        }
        for key in self.keys.drain(..) {
            to_device.extend_from_slice(&[4, 0, 0, 0]);
            to_device.extend_from_slice(&key);
        }
        to_device
    }

    /// `false` for a key past the bound: the end of the session could not release it (RA-061).
    fn notes_held(&mut self) -> bool {
        if let Ok(pointer) = <[u8; POINTER_BYTES]>::try_from(self.unread.as_slice()) {
            if pointer[0] == 5 {
                self.pointer = pointer;
            }
        } else if let Ok([4, down, _, _, key @ ..]) =
            <[u8; KEY_BYTES]>::try_from(self.unread.as_slice())
        {
            self.keys.retain(|held| *held != key);
            if down != 0 {
                if self.keys.len() == MOST_KEYS_DOWN {
                    return false;
                }
                self.keys.push(key);
            }
        }
        true
    }
}

/// The message that `start` begins, once its whole length is known. Keys and pointer moves are
/// known only when they are whole, so [`Viewer::note_held`] can read them.
fn message(start: &[u8]) -> Result<Option<Message>, NotAllowed> {
    let of = |kind, length| Ok(Some(Message { kind, length }));
    let whole = |kind, length| Ok((start.len() == length).then_some(Message { kind, length }));
    match start[0] {
        // A non-zero second byte is the answer to Apple's choice of session, which the gateway
        // does not pass: the Mac asks it only when a different person is at the screen.
        0 if start.get(1).is_some_and(|padding| *padding != 0) => Err(NotAllowed::MessageType),
        0 if start.len() < 2 => Ok(None),
        0 => of(Kind::Picture, 20),
        2 => match start {
            [_, _, high, low] => {
                let count = usize::from(u16::from_be_bytes([*high, *low]));
                if count > MOST_ENCODINGS {
                    return Err(NotAllowed::TooLong);
                }
                of(Kind::Picture, 4 + count * 4)
            }
            _ => Ok(None),
        },
        // Which part of the screen, and Apple's update without a request.
        3 => of(Kind::Picture, 10),
        9 => of(Kind::Picture, 16),
        4 => whole(Kind::Input, KEY_BYTES),
        5 => whole(Kind::Input, POINTER_BYTES),
        6 => sized_clipboard(start, 4, 8),
        // A request for the device's clipboard, which of Apple's displays to send, and notices of the
        // clipboard. The gateway passes a stream only when the device's clipboard may go to the client.
        11 | 13 | 21 => of(Kind::Picture, 8),
        31 => sized_clipboard(start, 12, 16),
        23 => apple_body(start, Kind::Input),
        33 => apple_body(start, Kind::Picture),
        _ => Err(NotAllowed::MessageType),
    }
}

/// A clipboard whose length is the four bytes at `at`, after a header of `header` bytes.
fn sized_clipboard(start: &[u8], at: usize, header: usize) -> Result<Option<Message>, NotAllowed> {
    let Some(length) = start.get(at..).and_then(|rest| rest.first_chunk::<4>()) else {
        return Ok(None);
    };
    let length = usize::try_from(u32::from_be_bytes(*length)).unwrap_or(usize::MAX);
    if length > LARGEST_CLIPBOARD {
        return Err(NotAllowed::TooLong);
    }
    Ok(Some(Message {
        kind: Kind::Clipboard,
        length: header + length,
    }))
}

/// Apple's messages that give the length of their body after two bytes.
fn apple_body(start: &[u8], kind: Kind) -> Result<Option<Message>, NotAllowed> {
    let [_, _, high, low] = start else {
        return Ok(None);
    };
    let length = usize::from(u16::from_be_bytes([*high, *low]));
    if length > LARGEST_APPLE_BODY {
        return Err(NotAllowed::TooLong);
    }
    Ok(Some(Message {
        kind,
        length: 4 + length,
    }))
}
