//! One message is a letter, the length of its content in four bytes (least significant first), and the content.

use std::io::{self, Read, Write};

use zeroize::Zeroizing;

/// More than one buffer of the microphone, and far less than what a wrong length could ask for.
const MAX_CONTENT: usize = 64 << 10;

/// The answer of macOS about the microphone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    NotAsked,
    /// A profile of an organization forbids it, so the person cannot allow it.
    Restricted,
    Denied,
    Allowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Say the permission. macOS shows nothing.
    Tell,
    /// Let macOS ask the person, if it did not ask before.
    Ask,
    Start,
    Stop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Permission(Permission),
    /// Samples of 16 bits, least significant byte first, one channel, 16,000 each second.
    Samples(Zeroizing<Vec<u8>>),
    /// The recording ended, and all its samples came before.
    Stopped,
    /// The microphone did not open. The permission says why, or there is no microphone.
    NotOpened,
}

#[derive(Debug, thiserror::Error)]
pub enum MessageError {
    #[error("the connection to the microphone program ended")]
    Io(#[from] io::Error),
    #[error("a message of the microphone program does not read")]
    Unknown,
}

fn write(to: &mut impl Write, letter: u8, content: &[u8]) -> Result<(), MessageError> {
    let length = u32::try_from(content.len()).map_err(|_| MessageError::Unknown)?;
    to.write_all(&[letter])?;
    to.write_all(&length.to_le_bytes())?;
    to.write_all(content)?;
    Ok(to.flush()?)
}

/// The letter of a message and its content.
type Message = (u8, Zeroizing<Vec<u8>>);

/// `None` when the other end closed the connection between two messages.
fn read(from: &mut impl Read) -> Result<Option<Message>, MessageError> {
    let mut letter = [0_u8; 1];
    match from.read_exact(&mut letter) {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        other => other?,
    }
    let mut length = [0_u8; 4];
    from.read_exact(&mut length)?;
    let length = usize::try_from(u32::from_le_bytes(length)).map_err(|_| MessageError::Unknown)?;
    if length > MAX_CONTENT {
        return Err(MessageError::Unknown);
    }
    let mut content = Zeroizing::new(vec![0; length]);
    from.read_exact(&mut content)?;
    Ok(Some((letter[0], content)))
}

impl Order {
    /// # Errors
    /// [`MessageError::Io`] when the connection ended.
    pub fn write(self, to: &mut impl Write) -> Result<(), MessageError> {
        let letter = match self {
            Self::Tell => b't',
            Self::Ask => b'a',
            Self::Start => b'r',
            Self::Stop => b's',
        };
        write(to, letter, &[])
    }

    /// # Errors
    /// [`MessageError`] when the connection ended inside a message, or for a message that is not an order.
    pub fn read(from: &mut impl Read) -> Result<Option<Self>, MessageError> {
        let Some((letter, content)) = read(from)? else {
            return Ok(None);
        };
        match (letter, content.as_slice()) {
            (b't', []) => Ok(Some(Self::Tell)),
            (b'a', []) => Ok(Some(Self::Ask)),
            (b'r', []) => Ok(Some(Self::Start)),
            (b's', []) => Ok(Some(Self::Stop)),
            _ => Err(MessageError::Unknown),
        }
    }
}

impl Reply {
    /// # Errors
    /// [`MessageError::Io`] when the connection ended.
    pub fn write(&self, to: &mut impl Write) -> Result<(), MessageError> {
        match self {
            Self::Permission(permission) => {
                let number = match permission {
                    Permission::NotAsked => 0,
                    Permission::Restricted => 1,
                    Permission::Denied => 2,
                    Permission::Allowed => 3,
                };
                write(to, b'p', &[number])
            }
            Self::Samples(samples) => write(to, b'd', samples),
            Self::Stopped => write(to, b'e', &[]),
            Self::NotOpened => write(to, b'n', &[]),
        }
    }

    /// # Errors
    /// [`MessageError`] when the connection ended inside a message, or for a message that is not a reply.
    pub fn read(from: &mut impl Read) -> Result<Option<Self>, MessageError> {
        let Some((letter, content)) = read(from)? else {
            return Ok(None);
        };
        match (letter, content.as_slice()) {
            (b'p', [0]) => Ok(Some(Self::Permission(Permission::NotAsked))),
            (b'p', [1]) => Ok(Some(Self::Permission(Permission::Restricted))),
            (b'p', [2]) => Ok(Some(Self::Permission(Permission::Denied))),
            (b'p', [3]) => Ok(Some(Self::Permission(Permission::Allowed))),
            (b'd', _) => Ok(Some(Self::Samples(content))),
            (b'e', []) => Ok(Some(Self::Stopped)),
            (b'n', []) => Ok(Some(Self::NotOpened)),
            _ => Err(MessageError::Unknown),
        }
    }
}
