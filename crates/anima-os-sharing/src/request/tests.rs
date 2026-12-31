use std::{fs, process::Command};

use super::{MAX_BYTES, MAX_REQUEST, Request, parse};

const BODY: &str = "ANIMA_TEST_REQUEST";
/// The unit of the broker may use 128 MiB, and a request more than ends it.
const MOST: u64 = 64 << 10;

fn large(before: &str, repeated: &str, after: &str) -> String {
    let room = usize::try_from(MAX_REQUEST).unwrap() - before.len() - after.len() - 1;
    let count = room / repeated.len();
    format!("{before}{}{after}", repeated.repeat(count))
}

fn hostile(number: usize) -> String {
    let id = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";
    match number {
        0 => large(
            &format!(r#"{{"action":"set-folders","id":"{id}","folders":["#),
            "0,",
            "0]}",
        ),
        1 => large(
            &format!(r#"{{"folders":[{{"id":"{id}","right":"read"}}"#),
            &format!(r#",{{"id":"{id}","right":"read"}}"#),
            &format!(r#"],"id":"{id}","action":"set-folders"}}"#),
        ),
        2 => large(r#"{"action":"list","more":["#, "[],", "0]}"),
        3 => large(r#"{"action":""#, "a", r#""}"#),
        4 => large(r#"["set-folders","#, "0,", "0]"),
        5 => large(
            r#"{"action":"preview-people","record":"","folders":["#,
            "0,",
            "0]}",
        ),
        6 => large(
            r#"{"action":"restore-people","folders":[],"record":["#,
            "{},",
            "0]}",
        ),
        7 => large(r#"{"action":"restore-people","more":{"a":["#, "[],", "0]}}"),
        _ => String::new(),
    }
}

fn peak() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("VmHWM:"));
    line.unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}

/// Each one in a program of its own, because only the largest use of a program can be read.
#[test]
fn no_request_fills_the_memory_of_the_broker() {
    if let Ok(number) = std::env::var(BODY) {
        let body = hostile(number.parse().unwrap());
        assert!(parse(body.as_bytes()).is_err());
        assert!(peak() < MOST, "{} KiB", peak());
        return;
    }
    for number in 0..8 {
        assert!(hostile(number).len() > 8 << 20);
        let told = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "request::tests::no_request_fills_the_memory_of_the_broker",
            ])
            .env(BODY, number.to_string())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&told.stdout);
        assert!(text.contains("1 passed"), "{number}: {text}");
    }
}

#[test]
fn only_the_people_of_an_earlier_server_may_be_long() {
    let long = "a".repeat(64 << 10);
    let id = "0199b1c2-7a10-7c3e-8f21-5d0e6a9b4c11";
    let short = |confirm: &str| {
        format!(r#"{{"action":"remove-person","id":"{id}","confirm":"{confirm}"}}"#)
    };
    assert!(parse(short("Anna").as_bytes()).is_ok());
    let refused = parse(short(&long).as_bytes()).map(drop).unwrap_err();
    assert_eq!(refused.to_string(), "The request is too long.");

    let record = "a".repeat(usize::try_from(MAX_BYTES).unwrap());
    for action in ["preview-people", "restore-people"] {
        let text = format!(r#"{{"action":"{action}","record":"{record}","folders":[]}}"#);
        assert!(parse(text.as_bytes()).is_ok(), "{action}");
        for wrong in [r#""more":1"#, r#""folders":[]"#, r#""action":"list""#] {
            let text = format!(r#"{{"action":"{action}","record":"","folders":[],{wrong}}}"#);
            assert!(parse(text.as_bytes()).is_err(), "{action} {wrong}");
        }
    }
    let text =
        format!(r#"{{"action":"preview-people","record":"","folders":[],"requestId":"{id}"}}"#);
    assert!(parse(text.as_bytes()).is_err());
    let text = text.replace("preview", "restore");
    let parsed = parse(text.as_bytes()).unwrap();
    let Request::RestorePeople { request_id, .. } = parsed else {
        panic!("{parsed:?}")
    };
    assert_eq!(request_id.unwrap().to_string(), id);
}
