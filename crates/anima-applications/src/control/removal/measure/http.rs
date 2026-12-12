//! Two bounded Docker volume reads on one retained Unix stream.

use std::{
    fmt::Write as _,
    io::{self, BufRead as _, BufReader, Read, Write},
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};

const HEADER_LIMIT: usize = 16 * 1024;
const BODY_LIMIT: usize = 256 * 1024;
const QUERY_LIMIT: usize = 24 * 1024;
const READ_WINDOW: Duration = Duration::from_secs(2);

pub(super) struct Connection {
    socket: BufReader<Timed>,
    overall: Instant,
}

impl Connection {
    pub(super) fn new(stream: UnixStream, overall: Instant) -> Self {
        Self {
            socket: BufReader::new(Timed {
                stream,
                deadline: overall,
            }),
            overall,
        }
    }

    pub(super) fn time_left(&self) -> bool {
        Instant::now() < self.overall
    }

    pub(super) fn volumes(&mut self, filters: &serde_json::Value) -> Option<Vec<u8>> {
        let now = Instant::now();
        if !self.time_left() {
            return None;
        }
        let query = encode(filters.to_string().as_bytes());
        if query.len() > QUERY_LIMIT || !self.socket.buffer().is_empty() {
            return None;
        }
        let connection = self.socket.get_mut();
        connection.deadline = self.overall.min(now + READ_WINDOW);
        write!(
            connection,
            "GET /volumes?filters={query} HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nConnection: keep-alive\r\n\r\n"
        )
        .ok()?;
        let framing = Framing::read(&mut self.socket)?;
        let body = match framing {
            Framing::Fixed(length) => fixed(&mut self.socket, length)?,
            Framing::Chunked => chunked(&mut self.socket)?,
        };
        (self.socket.get_ref().remaining().is_ok() && self.socket.buffer().is_empty())
            .then_some(body)
    }
}

struct Timed {
    stream: UnixStream,
    deadline: Instant,
}

impl Timed {
    fn remaining(&self) -> io::Result<Duration> {
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|time| !time.is_zero())
            .ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))
    }
}

impl Read for Timed {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.stream.set_read_timeout(Some(self.remaining()?))?;
        self.stream.read(bytes)
    }
}

impl Write for Timed {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.stream.set_write_timeout(Some(self.remaining()?))?;
        self.stream.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

enum Framing {
    Fixed(usize),
    Chunked,
}

impl Framing {
    fn read(socket: &mut BufReader<Timed>) -> Option<Self> {
        let mut headers = socket.take(u64::try_from(HEADER_LIMIT).ok()?);
        let status = line(&mut headers, 256)?;
        let mut parts = status.split_ascii_whitespace();
        if parts.next()? != "HTTP/1.1" || parts.next()? != "200" {
            return None;
        }
        let mut profile = Profile::default();
        let mut framing = None;
        loop {
            let raw = line(&mut headers, 8192)?;
            if raw.is_empty() {
                return if profile.confirmed() { framing } else { None };
            }
            let (name, value) = raw.split_once(':')?;
            if !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            {
                return None;
            }
            let value = value.trim();
            if name.eq_ignore_ascii_case("connection")
                && value
                    .split(',')
                    .any(|member| member.trim().eq_ignore_ascii_case("close"))
            {
                return None;
            }
            profile.header(name, value)?;
            let next = if name.eq_ignore_ascii_case("content-length") {
                let length = value.parse().ok().filter(|length| *length <= BODY_LIMIT)?;
                Some(Self::Fixed(length))
            } else if name.eq_ignore_ascii_case("transfer-encoding") {
                if !value.eq_ignore_ascii_case("chunked") {
                    return None;
                }
                Some(Self::Chunked)
            } else {
                None
            };
            if let Some(next) = next
                && framing.replace(next).is_some()
            {
                return None;
            }
        }
    }
}

/// Corroborate the independently pinned worker's reviewed response profile.
#[derive(Default)]
struct Profile {
    json: bool,
    engine: bool,
    api: bool,
}

impl Profile {
    fn header(&mut self, name: &str, value: &str) -> Option<()> {
        let (flag, matches) = if name.eq_ignore_ascii_case("content-type") {
            (
                &mut self.json,
                value.split(';').next()? == "application/json",
            )
        } else if name.eq_ignore_ascii_case("server") {
            (&mut self.engine, value == "Docker/29.1.3 (linux)")
        } else if name.eq_ignore_ascii_case("api-version") {
            (&mut self.api, value == "1.52")
        } else {
            return Some(());
        };
        if *flag || !matches {
            return None;
        }
        *flag = true;
        Some(())
    }

    const fn confirmed(&self) -> bool {
        self.json && self.engine && self.api
    }
}

fn line(reader: &mut impl io::BufRead, limit: u64) -> Option<String> {
    let mut text = String::new();
    reader.take(limit).read_line(&mut text).ok()?;
    text.truncate(text.strip_suffix("\r\n")?.len());
    Some(text)
}

fn fixed(socket: &mut impl Read, length: usize) -> Option<Vec<u8>> {
    let mut body = vec![0; length];
    socket.read_exact(&mut body).ok()?;
    Some(body)
}

fn chunked(socket: &mut BufReader<Timed>) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    for _ in 0..=256 {
        let size = usize::from_str_radix(&line(socket, 24)?, 16).ok()?;
        if size == 0 {
            return line(socket, 2)?.is_empty().then_some(body);
        }
        if size > BODY_LIMIT.saturating_sub(body.len()) {
            return None;
        }
        body.extend(fixed(socket, size)?);
        if !line(socket, 2)?.is_empty() {
            return None;
        }
    }
    None
}

fn encode(bytes: &[u8]) -> String {
    let mut encoded = String::new();
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}
