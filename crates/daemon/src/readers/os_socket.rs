//! One read of a report socket of the Anima OS image. For each connection such a socket runs one
//! fixed command as root and takes no request, so the daemon gets the output and no right.

use std::{path::Path, time::Duration};

use tokio::{io::AsyncReadExt as _, net::UnixStream};

/// The most bytes of one report.
pub const MOST_BYTES: u64 = 256 * 1024;

/// Why a report could not be read. Each text is fixed: nothing of the device is in it (LOG-007).
#[derive(Debug, thiserror::Error)]
pub enum Unreadable {
    #[error("the report socket of Anima OS could not be read")]
    Socket(#[source] std::io::Error),
    #[error("the report of Anima OS took too long")]
    Timeout,
    #[error("the report of Anima OS is larger than 256 KiB")]
    TooLarge,
    #[error("Anima OS gave no report")]
    NoReport,
}

/// The output of the command behind `socket`, or `Ok(None)` when there is no socket: an older
/// image, or not Anima OS.
///
/// # Errors
/// The socket refused the connection or broke, or the report took longer than `patience` or was
/// too large.
pub async fn read(socket: &Path, patience: Duration) -> Result<Option<Vec<u8>>, Unreadable> {
    let stream = match UnixStream::connect(socket).await {
        Ok(stream) => stream,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(Unreadable::Socket(error)),
    };
    let mut bytes = Vec::new();
    tokio::time::timeout(
        patience,
        stream.take(MOST_BYTES + 1).read_to_end(&mut bytes),
    )
    .await
    .map_err(|_| Unreadable::Timeout)?
    .map_err(Unreadable::Socket)?;
    if u64::try_from(bytes.len()).map_or(true, |read| read > MOST_BYTES) {
        return Err(Unreadable::TooLarge);
    }
    Ok(Some(bytes))
}
