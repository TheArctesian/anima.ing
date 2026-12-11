//! The frames of the channel (K12 Section 4.3): a 4-byte unsigned length, big-endian, then that
//! count of bytes. The reader refuses a length of 0 or above [`LARGEST`] before it reserves memory
//! for it, and reads exactly the length. The bytes of a frame can hold a sign-in, so each buffer
//! is wiped when it is dropped.

use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use zeroize::Zeroizing;

/// The largest frame: 1 MiB.
pub const LARGEST: usize = 1024 * 1024;

/// Why a frame was not read or written. Fixed words: never a byte of the frame.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum FrameError {
    #[error("a frame has the length 0")]
    Empty,
    #[error("a frame is larger than 1 MiB")]
    TooLarge,
    #[error("the channel ended inside a frame")]
    Truncated,
    #[error("the channel failed ({0:?})")]
    Io(std::io::ErrorKind),
}

impl From<std::io::Error> for FrameError {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::UnexpectedEof => Self::Truncated,
            kind => Self::Io(kind),
        }
    }
}

/// The length that a header gives, refused when it is 0 or above [`LARGEST`].
///
/// # Errors
/// [`FrameError::Empty`] or [`FrameError::TooLarge`].
pub fn length(header: [u8; 4]) -> Result<usize, FrameError> {
    let length = usize::try_from(u32::from_be_bytes(header)).map_err(|_| FrameError::TooLarge)?;
    match length {
        0 => Err(FrameError::Empty),
        length if length > LARGEST => Err(FrameError::TooLarge),
        length => Ok(length),
    }
}

/// Reads one frame. `None` when the channel ended cleanly before the first byte of a header.
///
/// # Errors
/// A [`FrameError`]; the channel must then close.
pub async fn read<R: AsyncRead + Unpin>(
    reader: &mut R,
) -> Result<Option<Zeroizing<Vec<u8>>>, FrameError> {
    let mut header = [0_u8; 4];
    let first = reader.read(&mut header).await?;
    if first == 0 {
        return Ok(None);
    }
    reader.read_exact(&mut header[first..]).await?;
    let mut body = Zeroizing::new(vec![0_u8; length(header)?]);
    reader.read_exact(&mut body).await?;
    Ok(Some(body))
}

/// Writes one frame and flushes it.
///
/// # Errors
/// [`FrameError::Empty`] or [`FrameError::TooLarge`] before a byte is written, or
/// [`FrameError::Io`].
pub async fn write<W: AsyncWrite + Unpin>(writer: &mut W, body: &[u8]) -> Result<(), FrameError> {
    let header = u32::try_from(body.len()).map_err(|_| FrameError::TooLarge)?;
    length(header.to_be_bytes())?;
    writer.write_all(&header.to_be_bytes()).await?;
    writer.write_all(body).await?;
    writer.flush().await?;
    Ok(())
}
