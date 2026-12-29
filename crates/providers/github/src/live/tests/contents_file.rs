use base64::{Engine as _, engine::general_purpose::STANDARD};
use source_exchange::{Body, Response};

use super::ok;
use crate::live::contents::{FileRead, file_parse};

fn file_body(size: u64, content: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "type": "file", "encoding": "base64", "name": "f.txt", "path": "d/f.txt",
        "size": size, "sha": "e".repeat(40), "content": content,
        "download_url": "https://raw.example/d/f.txt"
    }))
    .unwrap()
}

fn read(body: &[u8]) -> FileRead {
    file_parse(&ok(body)).unwrap()
}

#[test]
fn prj_030_base64_with_newlines_and_returns_decodes_the_same() {
    let plain = STANDARD.encode("one\ntwo");
    let wrapped = format!("{}\r\n{}\n", &plain[..4], &plain[4..]);

    let FileRead::Text { text, .. } = read(&file_body(7, &wrapped)) else {
        panic!("a text file was expected");
    };

    assert_eq!(text, "one\ntwo");
}

#[test]
fn prj_030_an_empty_file_is_empty_text() {
    let FileRead::Text { file, text } = read(&file_body(0, "")) else {
        panic!("a text file was expected");
    };

    assert_eq!((file.size, text.as_str()), (0, ""));
}

#[test]
fn prj_030_a_file_over_a_million_bytes_is_too_large_without_decoding() {
    let content = STANDARD.encode("small");

    let FileRead::TooLarge(Some(file)) = read(&file_body(1_000_001, &content)) else {
        panic!("too large was expected");
    };
    assert_eq!(file.size, 1_000_001);
    assert!(matches!(
        read(&file_body(1_000_000, &content)),
        FileRead::Text { .. }
    ));
}

#[test]
fn prj_030_empty_content_with_a_size_is_too_large() {
    assert!(matches!(
        read(&file_body(5_000_000, "")),
        FileRead::TooLarge(Some(_))
    ));
}

#[test]
fn prj_030_a_reply_cut_by_the_transport_is_too_large() {
    let cut = Response {
        link: None,
        status: 200,
        body: Body::TooLarge,
    };

    assert_eq!(file_parse(&cut).unwrap(), FileRead::TooLarge(None));
}

#[test]
fn prj_030_a_content_that_lies_about_its_size_is_still_too_large() {
    let content = STANDARD.encode(vec![b'a'; 1_000_001]);

    assert!(matches!(
        read(&file_body(10, &content)),
        FileRead::TooLarge(Some(_))
    ));
}

#[test]
fn prj_030_content_that_cannot_be_read_is_a_problem_with_fixed_words() {
    let garbage = file_body(4, "!!!! not base64 !!!!");
    let other_encoding = serde_json::to_vec(&serde_json::json!({
        "type": "file", "encoding": "utf-16", "name": "f", "path": "f", "size": 1,
        "sha": "e".repeat(40), "content": "QQ==", "download_url": "https://raw.example/f"
    }))
    .unwrap();
    let unknown_type = br#"{"type":"blob","name":"f","path":"f","sha":"x"}"#;

    for body in [garbage.as_slice(), other_encoding.as_slice(), unknown_type] {
        let problem = file_parse(&ok(body)).unwrap_err();
        assert_eq!(problem.code, "reply_unreadable");
        assert!(!problem.message.contains("base64 !!!!"));
    }
    let missing = Response {
        link: None,
        status: 404,
        body: Body::Read(b"{}"),
    };
    assert_eq!(file_parse(&missing).unwrap_err().code, "unexpected_status");
}
