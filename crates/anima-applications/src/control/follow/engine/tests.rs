use super::*;
use std::io::{BufRead, BufReader, Write};

fn server(answer: Vec<u8>, verify: impl FnOnce(&str) + Send + 'static) -> UnixStream {
    let (client, mut server) = UnixStream::pair().unwrap();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(&mut server);
        let mut request = String::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                break;
            }
            request.push_str(&line);
        }
        verify(&request);
        server.write_all(&answer).unwrap();
    });
    client
}

#[test]
fn h92_exact_log_path_and_chunked_framing_keep_source_lines() {
    let id = "a".repeat(64);
    let expected =
        format!("GET /v1.45/containers/{id}/logs?follow=1&stdout=1&stderr=1&tail=0 HTTP/1.1\r\n");
    let wire = server(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\na\nb\r\n2\r\nc\n\r\n0\r\n\r\n"
            .to_vec(),
        move |head| assert!(head.starts_with(&expected)),
    );
    let mut source = stream(wire, (&id, 0), || true).unwrap();
    let mut text = String::new();
    source.read_to_string(&mut text).unwrap();
    assert_eq!(text, "a\nbc\n");
}

#[test]
fn h92_duplicate_engine_body_headers_are_refused() {
    let answer =
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Length: 0\r\n\r\n".to_vec();
    let wire = server(answer, |_| {});
    assert!(stream(wire, (&"a".repeat(64), 0), || true).is_err());
}
