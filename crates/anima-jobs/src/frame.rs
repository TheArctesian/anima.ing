//! One JSON line for each message of the socket, in the limit of its length; the value of a secret
//! follows its line as counted bytes (`daemon_core::work::socket`).

use std::io;

use daemon_core::work::socket::{MAX_LINE_BYTES, MAX_SECRET_BYTES};
use serde::{Serialize, de::DeserializeOwned};
use tokio::io::{
    AsyncBufRead, AsyncBufReadExt as _, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _,
};
use zeroize::Zeroizing;

/// The next message; `None` at the end of the connection.
///
/// # Errors
/// When the line is too long or is not a message.
pub async fn read<T: DeserializeOwned>(
    reader: &mut (impl AsyncBufRead + Unpin),
) -> io::Result<Option<T>> {
    let mut line = Vec::new();
    let limit = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
    (&mut *reader)
        .take(limit)
        .read_until(b'\n', &mut line)
        .await?;
    if line.is_empty() {
        return Ok(None);
    }
    if line.last() != Some(&b'\n') {
        return Err(io::ErrorKind::InvalidData.into());
    }
    serde_json::from_slice(&line)
        .map(Some)
        .map_err(|_| io::ErrorKind::InvalidData.into())
}

/// # Errors
/// When the connection is gone.
pub async fn write<T: Serialize>(
    writer: &mut (impl AsyncWrite + Unpin),
    message: &T,
) -> io::Result<()> {
    let mut line = serde_json::to_vec(message).map_err(|_| io::ErrorKind::InvalidData)?;
    line.push(b'\n');
    writer.write_all(&line).await?;
    writer.flush().await
}

/// The value of one secret, which the program zeroes when it drops it.
///
/// # Errors
/// When the value is longer than the limit, or the connection ends before it.
pub async fn read_value(
    reader: &mut (impl AsyncBufRead + Unpin),
    bytes: usize,
) -> io::Result<Zeroizing<Vec<u8>>> {
    if bytes > MAX_SECRET_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut value = Zeroizing::new(vec![0; bytes]);
    reader.read_exact(&mut value).await?;
    Ok(value)
}
