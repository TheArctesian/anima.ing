use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::{TcpStream, UdpSocket},
};

use super::{LookupFailed, MAX_BYTES};

pub(super) async fn udp(
    endpoint: SocketAddr,
    request: &[u8],
    active: &(impl Fn() -> bool + Sync),
) -> Result<Vec<u8>, LookupFailed> {
    let any = if endpoint.is_ipv4() {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V6(Ipv6Addr::UNSPECIFIED)
    };
    let socket = UdpSocket::bind((any, 0)).await.map_err(|_| LookupFailed)?;
    socket.connect(endpoint).await.map_err(|_| LookupFailed)?;
    if !active() {
        return Err(LookupFailed);
    }
    let sent = socket.send(request).await.map_err(|_| LookupFailed)?;
    if sent != request.len() {
        return Err(LookupFailed);
    }
    let mut buffer = vec![0; MAX_BYTES + 1];
    let read = socket.recv(&mut buffer).await.map_err(|_| LookupFailed)?;
    if read > MAX_BYTES {
        return Err(LookupFailed);
    }
    buffer.truncate(read);
    Ok(buffer)
}

pub(super) async fn tcp(
    endpoint: SocketAddr,
    request: &[u8],
    active: &(impl Fn() -> bool + Sync),
) -> Result<Vec<u8>, LookupFailed> {
    if !active() {
        return Err(LookupFailed);
    }
    let mut stream = TcpStream::connect(endpoint)
        .await
        .map_err(|_| LookupFailed)?;
    if !active() {
        return Err(LookupFailed);
    }
    let length = u16::try_from(request.len()).map_err(|_| LookupFailed)?;
    let mut frame = Vec::with_capacity(request.len() + 2);
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(request);
    stream.write_all(&frame).await.map_err(|_| LookupFailed)?;
    let length = usize::from(stream.read_u16().await.map_err(|_| LookupFailed)?);
    if length > MAX_BYTES {
        return Err(LookupFailed);
    }
    let mut reply = vec![0; length];
    stream
        .read_exact(&mut reply)
        .await
        .map_err(|_| LookupFailed)?;
    Ok(reply)
}
