//! The first message of SMB (MS-SMB2 2.2.3), which tells whether a server speaks version 3. The
//! kernel gives one error for an old server and for a server that is off.
use std::{
    io::{self, Read as _, Write as _},
    net::{SocketAddr, TcpStream},
    time::Duration,
};

use uuid::Uuid;

use crate::{Error, Result};

const WAIT: Duration = Duration::from_secs(5);
const HEADER: usize = 64;
const DIALECTS: [u16; 3] = [0x0300, 0x0302, 0x0311];
/// The contexts of the request start here, at a multiple of eight.
const CONTEXTS: u32 = 112;

/// Succeeds when the server at `address` speaks SMB 3.
///
/// # Errors
/// `NoAnswer`: nothing answers there. `OldProtocol`: the server speaks only older versions.
pub fn require_version_3(address: SocketAddr) -> Result<()> {
    let mut stream = TcpStream::connect_timeout(&address, WAIT).map_err(|_| Error::NoAnswer)?;
    let ready = stream
        .set_read_timeout(Some(WAIT))
        .and_then(|()| stream.set_write_timeout(Some(WAIT)))
        .and_then(|()| stream.write_all(&request()));
    ready.map_err(|_| Error::NoAnswer)?;
    let mut answer = [0; 4 + HEADER + 6];
    match stream.read_exact(&mut answer) {
        Ok(()) if speaks_version_3(&answer[4..]) => Ok(()),
        Ok(()) => Err(Error::OldProtocol),
        // A server that knows only version 1 ends the connection, some after a short answer.
        Err(error) if ended(&error) => Err(Error::OldProtocol),
        Err(_) => Err(Error::NoAnswer),
    }
}

fn ended(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset
    )
}

fn speaks_version_3(answer: &[u8]) -> bool {
    let number = |at: usize| u16::from_le_bytes([answer[at], answer[at + 1]]);
    let accepted = answer[8..12] == [0; 4];
    answer.starts_with(b"\xfeSMB") && accepted && DIALECTS.contains(&number(HEADER + 4))
}

fn request() -> Vec<u8> {
    let mut message = Vec::with_capacity(256);
    message.extend(b"\xfeSMB");
    message.extend(64_u16.to_le_bytes());
    // No credit charge, no status, the command "negotiate".
    message.extend([0; 8]);
    message.extend(1_u16.to_le_bytes());
    message.resize(HEADER, 0);

    message.extend(36_u16.to_le_bytes());
    message.extend(3_u16.to_le_bytes());
    // Signing is possible.
    message.extend(1_u16.to_le_bytes());
    message.extend([0; 6]);
    message.extend(Uuid::now_v7().as_bytes());
    message.extend(CONTEXTS.to_le_bytes());
    message.extend(1_u16.to_le_bytes());
    message.extend([0; 2]);
    for dialect in DIALECTS {
        message.extend(dialect.to_le_bytes());
    }
    message.resize(HEADER + 48, 0);

    // The one context that version 3.1.1 demands: the hash SHA-512 with a salt.
    message.extend(1_u16.to_le_bytes());
    message.extend(38_u16.to_le_bytes());
    message.extend([0; 4]);
    message.extend(1_u16.to_le_bytes());
    message.extend(32_u16.to_le_bytes());
    message.extend(1_u16.to_le_bytes());
    message.extend(Uuid::now_v7().as_bytes());
    message.extend(Uuid::now_v7().as_bytes());

    let length = u32::try_from(message.len()).unwrap_or_default();
    let mut packet = length.to_be_bytes().to_vec();
    packet.append(&mut message);
    packet
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};

    /// A server that reads the request and gives `answer`.
    fn asked(answer: Option<Vec<u8>>) -> (Result<()>, Vec<u8>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = vec![0; 4 + 112 + 46];
            stream.read_exact(&mut request).unwrap();
            if let Some(answer) = answer {
                stream.write_all(&answer).unwrap();
            }
            request
        });
        (require_version_3(address), server.join().unwrap())
    }

    fn answer(status: u32, dialect: u16) -> Vec<u8> {
        let mut bytes = vec![0, 0, 0, 128];
        bytes.extend(b"\xfeSMB\x40\0\0\0");
        bytes.extend(status.to_le_bytes());
        bytes.resize(4 + HEADER, 0);
        bytes.extend([65, 0, 1, 0]);
        bytes.extend(dialect.to_le_bytes());
        bytes.resize(4 + 128, 0);
        bytes
    }

    #[test]
    fn only_version_3_is_accepted() {
        for dialect in DIALECTS {
            assert_eq!(asked(Some(answer(0, dialect))).0, Ok(()));
        }
        for old in [0x0202, 0x0210, 0x02ff] {
            assert_eq!(asked(Some(answer(0, old))).0, Err(Error::OldProtocol));
        }
        let not_supported = answer(0xC000_00BB, 0x0300);
        assert_eq!(asked(Some(not_supported)).0, Err(Error::OldProtocol));
        assert_eq!(asked(None).0, Err(Error::OldProtocol), "version 1 only");
        let first = b"\0\0\0\x23\xffSMB"
            .iter()
            .copied()
            .chain([0; 90])
            .collect();
        assert_eq!(asked(Some(first)).0, Err(Error::OldProtocol));
    }

    #[test]
    fn a_server_that_is_off_does_not_answer() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        assert_eq!(require_version_3(address), Err(Error::NoAnswer));
    }

    #[test]
    fn the_request_has_the_form_of_the_protocol() {
        let (_, request) = asked(None);
        assert_eq!(request[..4], 158_u32.to_be_bytes());
        let message = &request[4..];
        assert_eq!(message[12..14], [0, 0], "the command");
        assert_eq!(message[64..68], [36, 0, 3, 0]);
        assert_eq!(
            message[92..98],
            [112, 0, 0, 0, 1, 0],
            "where the context is"
        );
        assert_eq!(message[100..106], [0, 3, 2, 3, 0x11, 3]);
        assert_eq!(message[112..116], [1, 0, 38, 0]);
    }
}
