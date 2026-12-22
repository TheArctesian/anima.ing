//! Bounded frame reads for the applications listener.
use std::{
    io::{self, Read as _, Write as _},
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};

#[cfg(any(target_os = "linux", test))]
use std::net::Shutdown;

use anima_applications_wire::{
    Decision, MAX_COMPOSE_BYTES, MAX_ENVIRONMENT_BYTES, MAX_REPLY_BYTES, MAX_REQUEST_BYTES,
    Message, Reply,
};
use rustix::{
    io::Errno,
    net::{RecvFlags, recv},
};
use serde::de::DeserializeOwned;
use zeroize::Zeroizing;

const FRAME_TIME: Duration = Duration::from_secs(3);
const START_TIME: Duration = Duration::from_secs(25);

pub(super) fn receive(stream: &mut UnixStream) -> io::Result<Message> {
    frame(stream, MAX_REQUEST_BYTES, Instant::now() + FRAME_TIME)
}

/// The start of an item; a `Cancel` is not a start.
pub(super) fn await_start(stream: &mut UnixStream, deadline: Instant) -> io::Result<Decision> {
    let decision = frame(
        stream,
        MAX_REPLY_BYTES,
        deadline.min(Instant::now() + START_TIME),
    )?;
    if matches!(decision, Decision::Cancel) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(decision)
}

/// The daemon of a running apply, read without a wait (K10 Section 6.4.6, HOST-070).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Peer {
    Open,
    /// The daemon sent `Cancel`; the frame is read.
    Cancelled,
    /// The daemon closed the socket or sent something that is not a cancel.
    Closed,
}

pub(super) fn peer(stream: &UnixStream) -> Peer {
    if connected(stream) {
        return Peer::Open;
    }
    let Ok(mut reader) = stream.try_clone() else {
        return Peer::Closed;
    };
    match frame(&mut reader, MAX_REPLY_BYTES, Instant::now() + FRAME_TIME) {
        Ok(Decision::Cancel) => Peer::Cancelled,
        _ => Peer::Closed,
    }
}

pub(super) struct Files {
    pub compose: Zeroizing<Vec<u8>>,
    pub environment: Option<Zeroizing<Vec<u8>>>,
}

pub(super) fn receive_files(
    stream: &mut UnixStream,
    has_environment: bool,
    deadline: Instant,
) -> io::Result<Files> {
    let until = deadline.min(Instant::now() + START_TIME);
    let compose = file(stream, MAX_COMPOSE_BYTES, until)?;
    let environment = has_environment
        .then(|| file(stream, MAX_ENVIRONMENT_BYTES, until))
        .transpose()?;
    Ok(Files {
        compose,
        environment,
    })
}

pub(super) fn connected(stream: &UnixStream) -> bool {
    matches!(
        recv(
            stream,
            &mut [0_u8; 1][..],
            RecvFlags::PEEK | RecvFlags::DONTWAIT
        ),
        Err(Errno::AGAIN)
    )
}

fn file(
    stream: &mut UnixStream,
    limit: usize,
    deadline: Instant,
) -> io::Result<Zeroizing<Vec<u8>>> {
    let length = length(stream, deadline)?;
    if length > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut body = Zeroizing::new(vec![0; length]);
    read(stream, &mut body, deadline)?;
    Ok(body)
}

fn frame<T: DeserializeOwned>(
    stream: &mut UnixStream,
    limit: usize,
    deadline: Instant,
) -> io::Result<T> {
    let length = length(stream, deadline)?;
    if length == 0 || length > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut body = vec![0; length];
    read(stream, &mut body, deadline)?;
    serde_json::from_slice(&body).map_err(|_| io::ErrorKind::InvalidData.into())
}

fn length(stream: &mut UnixStream, deadline: Instant) -> io::Result<usize> {
    let mut length = [0; 4];
    read(stream, &mut length, deadline)?;
    Ok(u32::from_be_bytes(length) as usize)
}

fn read(stream: &mut UnixStream, mut rest: &mut [u8], deadline: Instant) -> io::Result<()> {
    while !rest.is_empty() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        stream.set_read_timeout(Some(remaining))?;
        match stream.read(rest) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(count) => rest = &mut rest[count..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

pub(super) fn send(stream: &UnixStream, reply: &Reply) -> io::Result<()> {
    let body = serde_json::to_vec(reply).map_err(|_| io::ErrorKind::InvalidData)?;
    let length = u32::try_from(body.len()).map_err(|_| io::ErrorKind::InvalidData)?;
    stream.set_write_timeout(Some(FRAME_TIME))?;
    let mut writer = stream;
    writer.write_all(&length.to_be_bytes())?;
    writer.write_all(&body)
}

pub(super) fn start_failed(kind: io::ErrorKind) -> Reply {
    use crate::execution::Fault;
    if matches!(kind, io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) {
        super::failed(Fault::LimitSeconds)
    } else {
        super::failed(Fault::CommandFailed)
    }
}

#[cfg(any(target_os = "linux", test))]
pub(super) fn send_follow(
    stream: &mut UnixStream,
    frame: &anima_applications_wire::FollowFrame,
    (deadline, mut current): (Instant, impl FnMut() -> bool),
) -> io::Result<()> {
    let body = Zeroizing::new(serde_json::to_vec(frame).map_err(|_| io::ErrorKind::InvalidData)?);
    if body.len() > anima_applications_wire::MAX_REPLY_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let length = u32::try_from(body.len()).map_err(|_| io::ErrorKind::InvalidData)?;
    let until = deadline.min(Instant::now() + std::time::Duration::from_millis(250));
    let result = send_before(stream, &length.to_be_bytes(), until, &mut current)
        .and_then(|()| send_before(stream, &body, until, &mut current));
    if result.is_err() {
        // A partial frame cannot be followed by an End or an ordinary reply.
        let _ = stream.shutdown(Shutdown::Both);
    }
    result
}

#[cfg(any(target_os = "linux", test))]
fn send_before(
    stream: &mut UnixStream,
    mut bytes: &[u8],
    deadline: Instant,
    current: &mut impl FnMut() -> bool,
) -> io::Result<()> {
    while !bytes.is_empty() {
        if !current() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        stream.set_write_timeout(Some(remaining))?;
        match stream.write(bytes) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(count) => bytes = &bytes[count..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follow_refusal_after_frame_header_writes_no_private_body() {
        let (mut write, mut read) = UnixStream::pair().unwrap();
        let frame = anima_applications_wire::FollowFrame::Line {
            text: "synthetic follow body".to_owned(),
            cut: false,
        };
        let mut calls = 0;
        let result = send_follow(
            &mut write,
            &frame,
            (Instant::now() + FRAME_TIME, || {
                calls += 1;
                calls == 1
            }),
        );
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert!(send(&write, &Reply::Succeeded).is_err());
        drop(write);
        let mut body = Vec::new();
        read.read_to_end(&mut body).unwrap();
        assert_eq!(body.len(), 4);
    }

    #[test]
    fn expired_follow_deadline_writes_no_frame_header() {
        let (mut write, mut read) = UnixStream::pair().unwrap();
        let frame = anima_applications_wire::FollowFrame::End {
            reason: anima_applications_wire::FollowEnd::Stopped,
        };
        let result = send_follow(&mut write, &frame, (Instant::now(), || true));
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
        drop(write);
        let mut body = Vec::new();
        read.read_to_end(&mut body).unwrap();
        assert_eq!(body.len(), 0);
    }
}
