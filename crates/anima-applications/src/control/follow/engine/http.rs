use std::{
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
};

use super::WAIT;

const HEADER: usize = 16 * 1024;

struct Checked<F> {
    stream: UnixStream,
    current: F,
}

impl<F: FnMut() -> bool> Read for Checked<F> {
    fn read(&mut self, destination: &mut [u8]) -> io::Result<usize> {
        while (self.current)() {
            match self.stream.read(destination) {
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) => {}
                other => return other,
            }
        }
        Err(io::ErrorKind::ConnectionAborted.into())
    }
}

enum Framing {
    Close,
    Fixed(u64),
    Chunked {
        left: u64,
        delimiter: bool,
        ended: bool,
    },
}

pub(super) struct Body<F> {
    socket: BufReader<Checked<F>>,
    framing: Framing,
}

pub(super) fn request<F: FnMut() -> bool>(
    mut stream: UnixStream,
    route: &str,
    mut current: F,
) -> io::Result<Body<F>> {
    if !current() {
        return Err(io::ErrorKind::ConnectionAborted.into());
    }
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WAIT))?;
    write!(
        stream,
        "GET /v1.45{route} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )?;
    let mut socket = BufReader::new(Checked { stream, current });
    let status = line(&mut socket, 128)?;
    if !status.starts_with(b"HTTP/1.1 200 ") {
        return Err(invalid());
    }
    let mut remaining = HEADER;
    let mut framing = None;
    loop {
        let bytes = line(&mut socket, remaining)?;
        remaining = remaining.checked_sub(bytes.len() + 2).ok_or_else(invalid)?;
        if bytes.is_empty() {
            break;
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| invalid())?;
        let (key, value) = text.split_once(':').ok_or_else(invalid)?;
        let field = if key.eq_ignore_ascii_case("content-length") {
            Some(Framing::Fixed(value.trim().parse().map_err(|_| invalid())?))
        } else if key.eq_ignore_ascii_case("transfer-encoding") {
            if !value.trim().eq_ignore_ascii_case("chunked") {
                return Err(invalid());
            }
            Some(Framing::Chunked {
                left: 0,
                delimiter: false,
                ended: false,
            })
        } else {
            None
        };
        if let Some(field) = field
            && framing.replace(field).is_some()
        {
            return Err(invalid());
        }
    }
    Ok(Body {
        socket,
        framing: framing.unwrap_or(Framing::Close),
    })
}

impl<F: FnMut() -> bool> Read for Body<F> {
    fn read(&mut self, destination: &mut [u8]) -> io::Result<usize> {
        if destination.is_empty() {
            return Ok(0);
        }
        let left = match &mut self.framing {
            Framing::Close => return self.socket.read(destination),
            Framing::Fixed(left) => left,
            Framing::Chunked {
                left,
                delimiter,
                ended,
            } => {
                if *ended {
                    return Ok(0);
                }
                if *left == 0 {
                    if *delimiter && !line(&mut self.socket, 2)?.is_empty() {
                        return Err(invalid());
                    }
                    let size = line(&mut self.socket, 32)?;
                    let size = std::str::from_utf8(&size).map_err(|_| invalid())?;
                    *left = u64::from_str_radix(size, 16).map_err(|_| invalid())?;
                    *delimiter = true;
                    *ended = *left == 0;
                }
                left
            }
        };
        if *left == 0 {
            return Ok(0);
        }
        let take = usize::try_from(*left)
            .unwrap_or(usize::MAX)
            .min(destination.len());
        let read = self.socket.read(&mut destination[..take])?;
        if read == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        *left -= read as u64;
        Ok(read)
    }
}

fn line(source: &mut impl BufRead, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    source.take(limit as u64).read_until(b'\n', &mut bytes)?;
    if !bytes.ends_with(b"\r\n") {
        return Err(invalid());
    }
    bytes.truncate(bytes.len() - 2);
    Ok(bytes)
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
