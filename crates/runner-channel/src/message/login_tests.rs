use std::fmt::Write as _;

use serde_json::{Value, json};
use zeroize::Zeroizing;

use super::{
    super::{FromHub, FromRunner, decode_from_hub, decode_from_runner},
    LoginState,
};
use crate::secret::LoginCode;

const LOGIN: &str = "0193d1d8-0000-7000-8000-000000000009";
const MARKER: &str = "zq-login-code-marker";

fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).expect("json")
}

fn step(value: &Value) -> bool {
    decode_from_runner(&bytes(value)).is_ok()
}

#[test]
fn it_3_a_code_is_one_line_of_plain_characters() {
    for good in ["a", "AB12-CD34E", "a_b.c~d#e", &"x".repeat(1024)] {
        assert!(LoginCode::new(Zeroizing::new(good.to_owned())).is_some());
    }
    for bad in ["", "a b", "a\nb", "a;b", "é", &"x".repeat(1025)] {
        let frame = json!({"type": "loginReply", "login": LOGIN, "code": bad});
        assert!(decode_from_hub(&bytes(&frame)).is_err(), "{bad:?}");
    }
}

#[test]
fn it_3_only_a_challenge_names_a_page() {
    let page = "https://vendor.example/page";
    let base = json!({"type": "loginStep", "login": LOGIN, "state": "challenge"});
    assert!(!step(&base), "a challenge with no page");
    let mut whole = base.clone();
    whole["url"] = json!(page);
    assert!(step(&whole));
    whole["code"] = json!("AB12-CD34E");
    let Ok(FromRunner::LoginStep(read)) = decode_from_runner(&bytes(&whole)) else {
        panic!("a step");
    };
    let shown = read.challenge.and_then(|c| c.code).expect("a code");
    assert_eq!(
        (read.state, shown.0.expose()),
        (LoginState::Challenge, "AB12-CD34E")
    );
    for url in [
        "http://vendor.example",
        "javascript:alert(1)",
        "https://a b",
    ] {
        let mut bad = base.clone();
        bad["url"] = json!(url);
        assert!(!step(&bad), "{url}");
    }
    let failed = json!({"type": "loginStep", "login": LOGIN, "state": "failed"});
    assert!(step(&failed));
    let mut named = failed;
    named["url"] = json!(page);
    assert!(!step(&named), "no other state names a page");
}

#[test]
fn it_3_no_debug_text_holds_a_code_a_page_or_a_login_file() {
    let reply = json!({"type": "loginReply", "login": LOGIN, "code": MARKER});
    let Ok(reply @ FromHub::LoginReply(_)) = decode_from_hub(&bytes(&reply)) else {
        panic!("a reply");
    };
    assert_eq!(
        serde_json::from_slice::<Value>(&reply.encode().expect("encoded")).expect("json")["code"],
        MARKER
    );
    let challenge = json!({"type": "loginStep", "login": LOGIN, "state": "challenge",
        "url": format!("https://vendor.example/{MARKER}"), "code": MARKER});
    let done =
        json!({"type": "loginDone", "login": LOGIN, "signIn": "enEtbG9naW4tY29kZS1tYXJrZXI="});
    let mut shown = format!("{reply:?}");
    for frame in [challenge, done] {
        let read = decode_from_runner(&bytes(&frame)).expect("a frame");
        write!(shown, "{read:?}").expect("text");
        assert_eq!(
            serde_json::from_slice::<Value>(&read.encode().expect("encoded")).expect("json"),
            frame
        );
    }
    assert!(
        !shown.contains("zq-") && !shown.contains("vendor"),
        "{shown}"
    );
}
