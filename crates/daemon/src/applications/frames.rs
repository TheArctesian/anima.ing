//! The frames of the owner socket: a 4-byte big-endian length, then that many bytes, never
//! more than the limit of the frame.
use anima_applications_wire::{MAX_REPLY_BYTES, Reply};
use serde::{Serialize, de::DeserializeOwned};
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};

use super::Error;
use zeroize::Zeroizing;

pub(super) async fn send(
    stream: &mut (impl AsyncWrite + Unpin),
    value: &impl Serialize,
    limit: usize,
) -> Result<(), Error> {
    let bytes = serde_json::to_vec(value).map_err(|_| Error::Protocol)?;
    frame(stream, &bytes, limit).await
}

pub(super) async fn frame(
    stream: &mut (impl AsyncWrite + Unpin),
    bytes: &[u8],
    limit: usize,
) -> Result<(), Error> {
    let length = u32::try_from(bytes.len()).map_err(|_| Error::Protocol)?;
    if bytes.len() > limit {
        return Err(Error::Protocol);
    }
    stream
        .write_u32(length)
        .await
        .map_err(|_| Error::Connection)?;
    stream.write_all(bytes).await.map_err(|_| Error::Connection)
}

pub(crate) async fn read(stream: &mut (impl tokio::io::AsyncRead + Unpin)) -> Result<Reply, Error> {
    read_within(stream, MAX_REPLY_BYTES).await
}

pub(super) async fn read_within<T: DeserializeOwned>(
    stream: &mut (impl tokio::io::AsyncRead + Unpin),
    limit: usize,
) -> Result<T, Error> {
    let length = stream.read_u32().await.map_err(|_| Error::Connection)? as usize;
    if length == 0 || length > limit {
        return Err(Error::Protocol);
    }
    let mut bytes = Zeroizing::new(vec![0; length]);
    stream
        .read_exact(&mut bytes)
        .await
        .map_err(|_| Error::Connection)?;
    serde_json::from_slice(&bytes).map_err(|_| Error::Protocol)
}
