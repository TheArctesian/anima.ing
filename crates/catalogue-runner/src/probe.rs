//! One look for the answer that an entry calls healthy.

use std::{
    io::{Read as _, Write as _},
    net::{SocketAddr, TcpStream},
    time::{Duration, Instant},
};

use catalogue::entry::{HealthTest, Reach};

const LARGEST_ANSWER: usize = 1 << 20;

pub(crate) fn answers(test: &HealthTest, address: SocketAddr, limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    let Ok(stream) = TcpStream::connect_timeout(&address, limit) else {
        return false;
    };
    match test.reach {
        Reach::Tcp => true,
        Reach::Http => read(stream, test, deadline).is_some_and(|answer| healthy(test, &answer)),
    }
}

/// Version 1.0 of HTTP, so that no answer comes in chunks and the server closes at the end.
fn read(mut stream: TcpStream, test: &HealthTest, deadline: Instant) -> Option<Vec<u8>> {
    let left =
        || Some(deadline.saturating_duration_since(Instant::now())).filter(|left| !left.is_zero());
    let port = stream.peer_addr().ok()?.port();
    let path = test.path.as_deref()?;
    stream.set_write_timeout(Some(left()?)).ok()?;
    write!(
        stream,
        "GET {path} HTTP/1.0\r\nHost: localhost:{port}\r\nUser-Agent: anima-catalogue-test\r\nAccept: */*\r\nConnection: close\r\n\r\n"
    )
    .ok()?;
    let mut answer = Vec::new();
    let mut block = [0_u8; 8192];
    while answer.len() < LARGEST_ANSWER {
        let Some(left) = left() else { break };
        stream.set_read_timeout(Some(left)).ok()?;
        match stream.read(&mut block) {
            Ok(0) | Err(_) => break,
            Ok(count) => answer.extend(block.iter().take(count)),
        }
        if test.body.is_none() && answer.contains(&b'\n') {
            break;
        }
    }
    Some(answer)
}

fn healthy(test: &HealthTest, answer: &[u8]) -> bool {
    let answer = String::from_utf8_lossy(answer);
    let mut first = answer.lines().next().unwrap_or_default().split(' ');
    let status = first
        .next()
        .filter(|version| version.starts_with("HTTP/1."))
        .and_then(|_| first.next()?.parse::<u16>().ok());
    let body = answer.split_once("\r\n\r\n").map_or("", |(_, body)| body);
    status.is_some_and(|status| test.statuses.contains(&status))
        && test
            .body
            .as_deref()
            .is_none_or(|wanted| body.contains(wanted))
}

#[cfg(test)]
mod tests {
    use super::healthy;
    use catalogue::entry::{HealthTest, Reach};

    fn test(body: Option<&str>) -> HealthTest {
        HealthTest {
            service: "app".to_owned(),
            port: 80,
            reach: Reach::Http,
            path: Some("/".to_owned()),
            statuses: vec![200, 302],
            body: body.map(str::to_owned),
            limit_seconds: 1,
        }
    }

    #[test]
    fn host_047_only_a_status_and_a_body_of_the_entry_are_healthy() {
        assert!(healthy(&test(None), b"HTTP/1.1 302 Found\r\n"));
        assert!(!healthy(&test(None), b"HTTP/1.1 502 Bad Gateway\r\n\r\n"));
        assert!(!healthy(&test(None), b"SSH-2.0-OpenSSH 200\r\n"));
        assert!(!healthy(&test(None), b""));
        assert!(healthy(
            &test(Some("ready")),
            b"HTTP/1.0 200 OK\r\n\r\nI am ready"
        ));
        assert!(!healthy(
            &test(Some("ready")),
            b"HTTP/1.0 200 OK\r\nX-Note: ready\r\n\r\nstarting"
        ));
    }
}
